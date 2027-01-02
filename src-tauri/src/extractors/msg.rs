//! Outlook `.msg` messages (MS-OXMSG): a Compound File Binary container of
//! MAPI property streams.
//!
//! Read directly with the `cfb` crate rather than a message-level crate so
//! every stream read is bounded, nothing is hex-expanded in memory, and a
//! malformed file fails with a typed error. A message is decoded like an
//! `.eml` in the shared container pipeline: its headers and body are the
//! parent's own text, by-value attachments are staged as members under the
//! shared budget (and then extracted by the leaf dispatcher, or recursed into
//! when they are themselves containers), and embedded messages become text
//! members rendered from their own property streams.
//!
//! Body preference: plain text (`PR_BODY`), else HTML (`PR_HTML`) through the
//! shared visible-text HTML reader, else compressed RTF (`PR_RTF_COMPRESSED`)
//! decompressed (MS-OXRTFCP) and reduced to text, including RTF that
//! encapsulates HTML.

use anyhow::{ensure, Context, Result};
use std::{collections::BTreeMap, io::{Cursor, Read}, path::Path};

use super::ExtractedDocument;

/// The CFB signature; `.msg`, legacy Office and `.pst`-free OLE files share it.
pub const CFB_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
const MAX_MESSAGE_BYTES: usize = 128 * 1024 * 1024;
const MAX_PROPERTY_BYTES: u64 = 16 * 1024 * 1024;
const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;
const MAX_ATTACHMENTS: usize = 1024;
const MAX_RECIPIENTS: usize = 4096;
const MAX_EMBEDDED_DEPTH: usize = 4;

const PT_STRING8: u16 = 0x001E;
const PT_UNICODE: u16 = 0x001F;
const PT_BINARY: u16 = 0x0102;
const PT_LONG: u16 = 0x0003;
const PT_SYSTIME: u16 = 0x0040;

const PR_SUBJECT: u16 = 0x0037;
const PR_CLIENT_SUBMIT_TIME: u16 = 0x0039;
const PR_SENT_REPRESENTING_NAME: u16 = 0x0042;
const PR_SENDER_NAME: u16 = 0x0C1A;
const PR_SENDER_EMAIL_ADDRESS: u16 = 0x0C1F;
const PR_RECIPIENT_TYPE: u16 = 0x0C15;
const PR_DISPLAY_CC: u16 = 0x0E03;
const PR_DISPLAY_TO: u16 = 0x0E04;
const PR_MESSAGE_DELIVERY_TIME: u16 = 0x0E06;
const PR_BODY: u16 = 0x1000;
const PR_RTF_COMPRESSED: u16 = 0x1009;
const PR_HTML: u16 = 0x1013;
const PR_DISPLAY_NAME: u16 = 0x3001;
const PR_EMAIL_ADDRESS: u16 = 0x3003;
const PR_CREATION_TIME: u16 = 0x3007;
const PR_ATTACH_DATA: u16 = 0x3701;
const PR_ATTACH_FILENAME: u16 = 0x3704;
const PR_ATTACH_METHOD: u16 = 0x3705;
const PR_ATTACH_LONG_FILENAME: u16 = 0x3707;
const PR_SMTP_ADDRESS: u16 = 0x39FE;
const PR_INTERNET_CPID: u16 = 0x3FDE;
const PR_MESSAGE_CODEPAGE: u16 = 0x3FFD;
const PR_SENDER_SMTP_ADDRESS: u16 = 0x5D01;
const ATTACH_EMBEDDED_MSG: u32 = 5;

pub fn is_cfb(path: &Path) -> bool {
    let mut magic = [0u8; 8];
    std::fs::File::open(path).and_then(|mut file| file.read_exact(&mut magic)).is_ok() && magic == CFB_MAGIC
}

type Cfb<'a> = cfb::CompoundFile<Cursor<&'a [u8]>>;

/// Fixed-size properties from a `__properties_version1.0` stream.
type FixedProps = BTreeMap<u16, (u16, [u8; 8])>;

struct Store<'a, 'b> {
    cfb: &'b mut Cfb<'a>,
    codepage: &'static encoding_rs::Encoding,
}

impl Store<'_, '_> {
    fn stream(&mut self, path: &str, limit: u64) -> Result<Option<Vec<u8>>> {
        if !self.cfb.is_stream(path) { return Ok(None); }
        let len = self.cfb.entry(path)?.len();
        ensure!(len <= limit, "Outlook message property {path} exceeds its {limit}-byte limit");
        let mut bytes = Vec::with_capacity(len as usize);
        self.cfb.open_stream(path)?.take(limit + 1).read_to_end(&mut bytes)?;
        ensure!(bytes.len() as u64 <= limit, "Outlook message property {path} grew beyond its limit");
        Ok(Some(bytes))
    }

    fn string(&mut self, prefix: &str, id: u16) -> Result<Option<String>> {
        if let Some(bytes) = self.stream(&format!("{prefix}__substg1.0_{id:04X}{PT_UNICODE:04X}"), MAX_PROPERTY_BYTES)? {
            let (text, _) = encoding_rs::UTF_16LE.decode_without_bom_handling(&bytes);
            return Ok(Some(text.trim_end_matches('\0').to_owned()).filter(|t| !t.trim().is_empty()));
        }
        if let Some(bytes) = self.stream(&format!("{prefix}__substg1.0_{id:04X}{PT_STRING8:04X}"), MAX_PROPERTY_BYTES)? {
            let (text, _) = self.codepage.decode_without_bom_handling(&bytes);
            return Ok(Some(text.trim_end_matches('\0').to_owned()).filter(|t| !t.trim().is_empty()));
        }
        Ok(None)
    }

    fn binary(&mut self, prefix: &str, id: u16, limit: u64) -> Result<Option<Vec<u8>>> {
        self.stream(&format!("{prefix}__substg1.0_{id:04X}{PT_BINARY:04X}"), limit)
    }

    /// `header` is 32 bytes for the top-level message, 24 for an embedded
    /// message, 8 for recipient and attachment objects.
    fn fixed(&mut self, prefix: &str, header: usize) -> Result<FixedProps> {
        let mut props = FixedProps::new();
        let Some(bytes) = self.stream(&format!("{prefix}__properties_version1.0"), 1024 * 1024)? else { return Ok(props) };
        for entry in bytes.get(header..).unwrap_or_default().chunks_exact(16) {
            let tag = u32::from_le_bytes(entry[..4].try_into().unwrap());
            props.insert((tag >> 16) as u16, (tag as u16, entry[8..16].try_into().unwrap()));
        }
        Ok(props)
    }

    fn children(&self, prefix: &str, starts: &str) -> Vec<String> {
        let storage = if prefix.is_empty() { "/".to_owned() } else { prefix.trim_end_matches('/').to_owned() };
        let mut names: Vec<String> = self.cfb.read_storage(&storage).map(|entries| entries
            .filter(|entry| entry.is_storage() && entry.name().starts_with(starts))
            .map(|entry| entry.name().to_owned()).collect()).unwrap_or_default();
        names.sort();
        names
    }
}

fn long(props: &FixedProps, id: u16) -> Option<u32> {
    props.get(&id).filter(|(kind, _)| *kind == PT_LONG).map(|(_, value)| u32::from_le_bytes(value[..4].try_into().unwrap()))
}

fn systime(props: &FixedProps, id: u16) -> Option<String> {
    let (kind, value) = props.get(&id)?;
    (*kind == PT_SYSTIME).then(|| filetime_to_utc(u64::from_le_bytes(*value))).flatten()
}

/// FILETIME (100 ns since 1601-01-01) as `YYYY-MM-DD HH:MM:SS UTC`.
fn filetime_to_utc(filetime: u64) -> Option<String> {
    let unix = (filetime / 10_000_000).checked_sub(11_644_473_600)? as i64;
    let (days, seconds) = (unix.div_euclid(86_400), unix.rem_euclid(86_400));
    // Civil-from-days (Howard Hinnant), valid for the whole FILETIME range.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (1601..=9999).contains(&year).then(|| format!("{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC", seconds / 3600, seconds % 3600 / 60, seconds % 60))
}

fn codepage_encoding(codepage: u32) -> &'static encoding_rs::Encoding {
    use encoding_rs::*;
    match codepage {
        65001 => UTF_8, 1250 => WINDOWS_1250, 1251 => WINDOWS_1251, 1253 => WINDOWS_1253, 1254 => WINDOWS_1254,
        1255 => WINDOWS_1255, 1256 => WINDOWS_1256, 1257 => WINDOWS_1257, 1258 => WINDOWS_1258,
        874 => WINDOWS_874, 932 => SHIFT_JIS, 936 => GBK, 949 => EUC_KR, 950 => BIG5, 20866 => KOI8_R,
        21866 => KOI8_U, 28592 => ISO_8859_2, 28595 => ISO_8859_5, 28597 => ISO_8859_7, 28605 => ISO_8859_15,
        50220..=50222 => ISO_2022_JP, 51932 => EUC_JP, 54936 => GB18030,
        _ => WINDOWS_1252,
    }
}

/// One rendered message: headings and body text plus its attachment objects.
struct Rendered {
    doc: ExtractedDocument,
    attachments: Vec<String>,
}

fn heading(doc: &mut ExtractedDocument, label: &str, value: &str) {
    let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if value.is_empty() { return; }
    let value: String = value.chars().take(16 * 1024).collect();
    let line = format!("{label}: {value}");
    doc.full_text.push_str(&line);
    doc.full_text.push('\n');
    doc.headings.push(line);
}

fn render(store: &mut Store<'_, '_>, prefix: &str, header: usize) -> Result<Rendered> {
    let props = store.fixed(prefix, header)?;
    if let Some(codepage) = long(&props, PR_INTERNET_CPID).or_else(|| long(&props, PR_MESSAGE_CODEPAGE)) {
        store.codepage = codepage_encoding(codepage);
    }
    let mut doc = ExtractedDocument { ext: "msg".into(), ..Default::default() };
    if let Some(subject) = store.string(prefix, PR_SUBJECT)? { heading(&mut doc, "Subject", &subject); }

    let name = store.string(prefix, PR_SENDER_NAME)?.or(store.string(prefix, PR_SENT_REPRESENTING_NAME)?);
    let address = store.string(prefix, PR_SENDER_SMTP_ADDRESS)?
        .or(store.string(prefix, PR_SENDER_EMAIL_ADDRESS)?.filter(|a| a.contains('@')));
    let from = match (name, address) {
        (Some(name), Some(address)) if !name.contains(&address) => format!("{name} <{address}>"),
        (Some(name), _) => name,
        (None, Some(address)) => address,
        (None, None) => String::new(),
    };
    heading(&mut doc, "From", &from);

    let (mut to, mut cc) = (Vec::new(), Vec::new());
    let recipients = store.children(prefix, "__recip_version1.0_#");
    ensure!(recipients.len() <= MAX_RECIPIENTS, "Outlook message has more than {MAX_RECIPIENTS} recipients");
    for recipient in recipients {
        let path = format!("{prefix}{recipient}/");
        let recipient_props = store.fixed(&path, 8)?;
        let display = store.string(&path, PR_DISPLAY_NAME)?;
        let address = store.string(&path, PR_SMTP_ADDRESS)?.or(store.string(&path, PR_EMAIL_ADDRESS)?.filter(|a| a.contains('@')));
        let entry = match (display, address) {
            (Some(display), Some(address)) if !display.contains(&address) => format!("{display} <{address}>"),
            (Some(display), _) => display,
            (None, Some(address)) => address,
            (None, None) => continue,
        };
        match long(&recipient_props, PR_RECIPIENT_TYPE) { Some(2) => cc.push(entry), Some(3) => {}, _ => to.push(entry) }
    }
    let to = if to.is_empty() { store.string(prefix, PR_DISPLAY_TO)?.unwrap_or_default() } else { to.join("; ") };
    let cc = if cc.is_empty() { store.string(prefix, PR_DISPLAY_CC)?.unwrap_or_default() } else { cc.join("; ") };
    heading(&mut doc, "To", &to);
    heading(&mut doc, "Cc", &cc);
    let date = systime(&props, PR_CLIENT_SUBMIT_TIME).or_else(|| systime(&props, PR_MESSAGE_DELIVERY_TIME))
        .or_else(|| systime(&props, PR_CREATION_TIME));
    if let Some(date) = date { heading(&mut doc, "Date", &date); }
    doc.full_text.push('\n');

    let body = if let Some(text) = store.string(prefix, PR_BODY)? {
        text
    } else if let Some(html) = html_body(store, prefix)? {
        doc.tags.push("extraction:msg-html-body".into());
        super::html::visible_html(&html)?
    } else if let Some(rtf) = store.binary(prefix, PR_RTF_COMPRESSED, MAX_PROPERTY_BYTES)? {
        doc.tags.push("extraction:msg-rtf-body".into());
        rtf_to_text(&decompress_rtf(&rtf, MAX_TEXT_BYTES)?)
    } else {
        String::new()
    };
    ensure!(body.len() <= MAX_TEXT_BYTES, "Outlook message body exceeds the 16 MiB limit");
    doc.full_text.push_str(body.trim_end());
    doc.full_text.push('\n');
    let attachments = store.children(prefix, "__attach_version1.0_#");
    ensure!(attachments.len() <= MAX_ATTACHMENTS, "Outlook message has more than {MAX_ATTACHMENTS} attachments");
    Ok(Rendered { doc, attachments })
}

fn html_body(store: &mut Store<'_, '_>, prefix: &str) -> Result<Option<String>> {
    if let Some(html) = store.string(prefix, PR_HTML)? { return Ok(Some(html)); }
    let Some(bytes) = store.binary(prefix, PR_HTML, MAX_PROPERTY_BYTES)? else { return Ok(None) };
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => store.codepage.decode_without_bom_handling(&bytes).0.into_owned(),
    };
    Ok(Some(text))
}

struct Attachment {
    name: String,
    data: Option<Vec<u8>>,
    embedded: Option<ExtractedDocument>,
}

fn attachment(store: &mut Store<'_, '_>, prefix: &str, storage: &str, member_limit: u64, depth: usize) -> Result<Attachment> {
    let path = format!("{prefix}{storage}/");
    let props = store.fixed(&path, 8)?;
    let name = store.string(&path, PR_ATTACH_LONG_FILENAME)?
        .or(store.string(&path, PR_ATTACH_FILENAME)?)
        .or(store.string(&path, PR_DISPLAY_NAME)?);
    let embedded_storage = format!("{path}__substg1.0_{PR_ATTACH_DATA:04X}000D/");
    if long(&props, PR_ATTACH_METHOD) == Some(ATTACH_EMBEDDED_MSG) && store.cfb.is_storage(embedded_storage.trim_end_matches('/')) {
        ensure!(depth < MAX_EMBEDDED_DEPTH, "Outlook embedded messages nest deeper than {MAX_EMBEDDED_DEPTH} levels");
        let saved = store.codepage;
        let mut nested = render(store, &embedded_storage, 24)?;
        // Attachments of an embedded message are listed by name only.
        for child in std::mem::take(&mut nested.attachments) {
            let child = attachment(store, &embedded_storage, &child, member_limit, depth + 1)?;
            match child.embedded {
                Some(inner) => { nested.doc.full_text.push_str("\nEmbedded message\n"); nested.doc.full_text.push_str(&inner.full_text); }
                None => heading(&mut nested.doc, "Attachment", &child.name),
            }
        }
        store.codepage = saved;
        let subject = nested.doc.headings.first().and_then(|h| h.strip_prefix("Subject: ")).map(str::to_owned);
        let base = name.or(subject).unwrap_or_else(|| "embedded message".into());
        return Ok(Attachment { name: format!("{base}.txt"), data: None, embedded: Some(nested.doc) });
    }
    let data = store.binary(&path, PR_ATTACH_DATA, member_limit)?;
    Ok(Attachment { name: name.unwrap_or_else(|| "attachment.bin".into()), data, embedded: None })
}

fn open(bytes: &[u8]) -> Result<Cfb<'_>> {
    ensure!(bytes.starts_with(&CFB_MAGIC), "Not an Outlook message (Compound File signature missing)");
    // The CFB reader validates sector chains, but treat any panic on a
    // hostile file as a typed failure, not a crashed worker.
    std::panic::catch_unwind(|| cfb::CompoundFile::open(Cursor::new(bytes)))
        .map_err(|_| anyhow::anyhow!("Outlook message structure is malformed"))?
        .context("reading the Outlook message structure")
}

fn guarded<T>(work: impl FnOnce() -> Result<T>) -> Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
        .map_err(|_| anyhow::anyhow!("Outlook message structure is malformed"))?
}

/// Parse one message's own text and stage its attachments for the shared
/// container walker, mirroring `eml::decode_container`.
pub(crate) fn decode_container(path: &Path, depth: usize, budget: &mut super::container::Budget) -> Result<super::container::DecodedContainer> {
    use super::container::{next_occurrence, stage_entry, DecodedContainer};
    use crisp_index_protocol::{ContainerEntryKind, ContainerOmissionReason, normalize_member_name};
    let raw = super::html::read_bounded(path, MAX_MESSAGE_BYTES)?;
    let mut cfb = open(&raw)?;
    let member_limit = budget.limits.member_bytes;
    guarded(|| {
        let mut store = Store { cfb: &mut cfb, codepage: encoding_rs::WINDOWS_1252 };
        let rendered = render(&mut store, "/", 32)?;
        let mut own = rendered.doc;
        let mut entries = Vec::new();
        let mut names = BTreeMap::new();
        for (index, storage) in rendered.attachments.iter().enumerate() {
            budget.discover(depth + 1)?;
            let found = attachment(&mut store, "/", storage, member_limit, 0)?;
            let name = match normalize_member_name(&found.name) {
                Ok(name) => name,
                Err(_) => { budget.omitted(if found.name.is_empty() { "[unnamed attachment]" } else { &found.name }, ContainerOmissionReason::UnsafeName); continue; }
            };
            let occurrence = next_occurrence(&mut names, &name);
            if let Some(embedded) = found.embedded {
                let bytes = embedded.full_text.clone().into_bytes();
                let mut staged = stage_entry(&mut bytes.as_slice(), name, ContainerEntryKind::MimePart, index, occurrence, Some(bytes.len() as u64), budget)?;
                staged.document = Some(ExtractedDocument { full_text: embedded.full_text, ext: "txt".into(), ..Default::default() });
                entries.push(staged);
            } else if let Some(data) = found.data {
                entries.push(stage_entry(&mut data.as_slice(), name, ContainerEntryKind::MimePart, index, occurrence, Some(data.len() as u64), budget)?);
            } else {
                // OLE objects and by-reference attachments carry no file bytes.
                budget.omitted(&name, ContainerOmissionReason::Unsupported);
            }
        }
        own.tags.sort();
        own.tags.dedup();
        Ok(DecodedContainer { own, entries })
    })
}

/// Standalone extraction (no attachment expansion): headers and body, with
/// attachment names. Used where the container pipeline is not wanted.
pub fn extract(path: &Path) -> Result<ExtractedDocument> {
    let raw = super::html::read_bounded(path, MAX_MESSAGE_BYTES)?;
    let mut cfb = open(&raw)?;
    guarded(|| {
        let mut store = Store { cfb: &mut cfb, codepage: encoding_rs::WINDOWS_1252 };
        let rendered = render(&mut store, "/", 32)?;
        let mut doc = rendered.doc;
        for storage in rendered.attachments {
            let name = store.string(&format!("/{storage}/"), PR_ATTACH_LONG_FILENAME)?
                .or(store.string(&format!("/{storage}/"), PR_DISPLAY_NAME)?).unwrap_or_else(|| "attachment".into());
            heading(&mut doc, "Attachment", &name);
        }
        Ok(doc)
    })
}

// ── Compressed RTF (MS-OXRTFCP) ──────────────────────────────────────────

const RTF_PREBUF: &[u8] = b"{\\rtf1\\ansi\\mac\\deff0\\deftab720{\\fonttbl;}{\\f0\\fnil \\froman \\fswiss \\fmodern \\fscript \\fdecor MS Sans SerifSymbolArialTimes New RomanCourier{\\colortbl\\red0\\green0\\blue0\r\n\\par \\pard\\plain\\f0\\fs20\\b\\i\\u\\tab\\tx";

pub(crate) fn decompress_rtf(data: &[u8], limit: usize) -> Result<Vec<u8>> {
    ensure!(data.len() >= 16, "Compressed RTF header is truncated");
    let le = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) as usize;
    let (compressed, raw, magic) = (le(0), le(4), le(8));
    ensure!(raw <= limit, "Decompressed RTF exceeds its byte limit");
    match magic {
        0x414C_454D => return Ok(data[16..].iter().copied().take(raw).collect()), // "MELA": stored
        0x7546_5A4C => {} // "LZFu"
        _ => anyhow::bail!("Unknown compressed RTF format"),
    }
    let end = data.len().min(compressed.saturating_add(4));
    let mut dictionary = [0u8; 4096];
    dictionary[..RTF_PREBUF.len()].copy_from_slice(RTF_PREBUF);
    let mut write = RTF_PREBUF.len();
    let mut out = Vec::with_capacity(raw);
    let mut at = 16;
    while at < end {
        let flags = data[at];
        at += 1;
        for bit in 0..8 {
            if at >= end { break; }
            if flags & (1 << bit) == 0 {
                let byte = data[at];
                at += 1;
                out.push(byte);
                dictionary[write] = byte;
                write = (write + 1) & 0xFFF;
            } else {
                if at + 1 >= end { break; }
                let word = (usize::from(data[at]) << 8) | usize::from(data[at + 1]);
                at += 2;
                let (offset, length) = (word >> 4, (word & 0xF) + 2);
                if offset == write { return Ok(out); }
                for index in 0..length {
                    let byte = dictionary[(offset + index) & 0xFFF];
                    out.push(byte);
                    dictionary[write] = byte;
                    write = (write + 1) & 0xFFF;
                }
            }
            ensure!(out.len() <= limit, "Decompressed RTF exceeds its byte limit");
        }
    }
    Ok(out)
}

/// Reduce RTF to text: groups that are ignorable destinations (`{\*…}`) or
/// known non-text tables are skipped, `\htmlrtf` spans (RTF-only parts of
/// HTML-encapsulating RTF) are dropped, `\'hh` bytes are decoded with the
/// document's ANSI code page, and `\uN` escapes honour `\ucN`.
pub(crate) fn rtf_to_text(rtf: &[u8]) -> String {
    const SKIP: &[&str] = &["fonttbl", "colortbl", "stylesheet", "info", "pict", "object", "themedata", "colorschememapping",
        "datastore", "latentstyles", "listtable", "listoverridetable", "rsidtbl", "generator", "xmlnstbl", "fldinst",
        "header", "footer", "headerl", "headerr", "footerl", "footerr", "filetbl", "revtbl", "pgdsctbl", "mmathPr"];
    #[derive(Clone, Copy)]
    struct State { skip: bool, html_rtf: bool, uc: usize }
    let mut stack: Vec<State> = Vec::new();
    let mut state = State { skip: false, html_rtf: false, uc: 1 };
    let mut encoding = encoding_rs::WINDOWS_1252;
    let mut out = String::new();
    let mut pending: Vec<u8> = Vec::new();
    let mut skip_chars = 0usize;
    let mut group_start = false;
    let mut at = 0;
    let flush = |pending: &mut Vec<u8>, out: &mut String, encoding: &'static encoding_rs::Encoding| {
        if !pending.is_empty() { out.push_str(&encoding.decode_without_bom_handling(pending).0); pending.clear(); }
    };
    while at < rtf.len() && out.len() < MAX_TEXT_BYTES {
        let byte = rtf[at];
        let visible = !state.skip && !state.html_rtf;
        match byte {
            b'{' => {
                flush(&mut pending, &mut out, encoding);
                if stack.len() >= 512 { break; }
                stack.push(state);
                group_start = true;
                at += 1;
                continue;
            }
            b'}' => {
                flush(&mut pending, &mut out, encoding);
                state = stack.pop().unwrap_or(state);
                at += 1;
            }
            b'\\' => {
                let next = rtf.get(at + 1).copied().unwrap_or(b' ');
                if next.is_ascii_alphabetic() {
                    let start = at + 1;
                    let mut end = start;
                    while end < rtf.len() && rtf[end].is_ascii_alphabetic() && end - start < 32 { end += 1; }
                    let word = std::str::from_utf8(&rtf[start..end]).unwrap_or("");
                    let mut param_end = end;
                    if param_end < rtf.len() && rtf[param_end] == b'-' { param_end += 1; }
                    while param_end < rtf.len() && rtf[param_end].is_ascii_digit() && param_end - end < 11 { param_end += 1; }
                    let param: Option<i64> = std::str::from_utf8(&rtf[end..param_end]).ok().and_then(|p| p.parse().ok());
                    at = param_end;
                    if rtf.get(at) == Some(&b' ') { at += 1; }
                    if !matches!(word, "u" | "uc") { flush(&mut pending, &mut out, encoding); }
                    if group_start && SKIP.contains(&word) { state.skip = true; }
                    group_start = false;
                    match word {
                        "ansicpg" => if let Some(cp) = param { encoding = codepage_encoding(cp as u32); },
                        "uc" => state.uc = param.unwrap_or(1).clamp(0, 8) as usize,
                        "htmlrtf" => state.html_rtf = param != Some(0),
                        "bin" => { at = at.saturating_add(param.unwrap_or(0).max(0) as usize); }
                        "u" if visible => {
                            let value = param.unwrap_or(0);
                            let code = if value < 0 { value + 65_536 } else { value } as u32;
                            if let Some(ch) = char::from_u32(code) { out.push(ch); }
                            skip_chars = state.uc;
                        }
                        "par" | "line" | "sect" | "page" | "row" if visible => out.push('\n'),
                        "tab" | "cell" if visible => out.push('\t'),
                        "emdash" if visible => out.push('—'),
                        "endash" if visible => out.push('–'),
                        "bullet" if visible => out.push('•'),
                        "lquote" if visible => out.push('‘'),
                        "rquote" if visible => out.push('’'),
                        "ldblquote" if visible => out.push('“'),
                        "rdblquote" if visible => out.push('”'),
                        _ => {}
                    }
                    continue;
                }
                group_start = false;
                match next {
                    b'*' => { state.skip = true; at += 2; }
                    b'\'' => {
                        let hex = rtf.get(at + 2..at + 4).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
                        at += 4;
                        if let Some(value) = hex {
                            if skip_chars > 0 { skip_chars -= 1; } else if visible { pending.push(value); }
                        }
                    }
                    b'~' => { if visible { out.push('\u{a0}'); } at += 2; }
                    b'_' => { if visible { out.push('-'); } at += 2; }
                    b'\r' | b'\n' => { if visible { out.push('\n'); } at += 2; }
                    b'\\' | b'{' | b'}' => { if visible { flush(&mut pending, &mut out, encoding); out.push(next as char); } at += 2; }
                    _ => at += 2,
                }
                continue;
            }
            b'\r' | b'\n' => at += 1,
            _ => {
                flush(&mut pending, &mut out, encoding);
                if skip_chars > 0 { skip_chars -= 1; }
                else if visible { out.push(byte as char); }
                at += 1;
            }
        }
        group_start = false;
    }
    flush(&mut pending, &mut out, encoding);
    out.lines().map(str::trim_end).collect::<Vec<_>>().join("\n").trim().to_owned()
}

#[cfg(test)]
pub(crate) mod fixtures {
    use super::*;
    use std::io::Write;

    pub fn utf16(text: &str) -> Vec<u8> { text.encode_utf16().flat_map(u16::to_le_bytes).collect() }

    fn props(header: usize, entries: &[(u16, u16, u64)]) -> Vec<u8> {
        let mut out = vec![0u8; header];
        for (id, kind, value) in entries {
            out.extend(((u32::from(*id) << 16) | u32::from(*kind)).to_le_bytes());
            out.extend(6u32.to_le_bytes());
            out.extend(value.to_le_bytes());
        }
        out
    }

    fn write(cfb: &mut cfb::CompoundFile<Cursor<Vec<u8>>>, path: &str, bytes: &[u8]) {
        cfb.create_stream(path).unwrap().write_all(bytes).unwrap();
    }

    fn string(cfb: &mut cfb::CompoundFile<Cursor<Vec<u8>>>, prefix: &str, id: u16, text: &str) {
        write(cfb, &format!("{prefix}__substg1.0_{id:04X}001F"), &utf16(text));
    }

    /// 2024-03-01 09:30:00 UTC as FILETIME.
    pub const SUBMIT: u64 = (1_709_285_400 + 11_644_473_600) * 10_000_000;

    pub struct Options<'a> { pub body: Option<&'a str>, pub html: Option<&'a [u8]>, pub rtf: Option<&'a [u8]>, pub attachments: bool }

    pub fn message(options: Options<'_>) -> Vec<u8> {
        let mut cfb = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
        write(&mut cfb, "/__properties_version1.0", &props(32, &[(PR_CLIENT_SUBMIT_TIME, PT_SYSTIME, SUBMIT), (PR_INTERNET_CPID, PT_LONG, 65001)]));
        string(&mut cfb, "/", PR_SUBJECT, "Quartalsbericht Entwurf");
        string(&mut cfb, "/", PR_SENDER_NAME, "Erika Muster");
        string(&mut cfb, "/", PR_SENDER_SMTP_ADDRESS, "erika@example.test");
        string(&mut cfb, "/", PR_DISPLAY_TO, "Max Beispiel");
        if let Some(body) = options.body { string(&mut cfb, "/", PR_BODY, body); }
        if let Some(html) = options.html { write(&mut cfb, &format!("/__substg1.0_{PR_HTML:04X}0102"), html); }
        if let Some(rtf) = options.rtf { write(&mut cfb, &format!("/__substg1.0_{PR_RTF_COMPRESSED:04X}0102"), rtf); }
        for (index, (name, kind)) in [("Max Beispiel", 1u64), ("Team Kultur", 2)].iter().enumerate() {
            let prefix = format!("/__recip_version1.0_#{index:08X}/");
            cfb.create_storage(prefix.trim_end_matches('/')).unwrap();
            write(&mut cfb, &format!("{prefix}__properties_version1.0"), &props(8, &[(PR_RECIPIENT_TYPE, PT_LONG, *kind)]));
            string(&mut cfb, &prefix, PR_DISPLAY_NAME, name);
            string(&mut cfb, &prefix, PR_SMTP_ADDRESS, &format!("{}@example.test", name.split(' ').next().unwrap().to_lowercase()));
        }
        if options.attachments {
            let first = "/__attach_version1.0_#00000000/";
            cfb.create_storage(first.trim_end_matches('/')).unwrap();
            write(&mut cfb, &format!("{first}__properties_version1.0"), &props(8, &[(PR_ATTACH_METHOD, PT_LONG, 1)]));
            string(&mut cfb, first, PR_ATTACH_LONG_FILENAME, "notizen.txt");
            write(&mut cfb, &format!("{first}__substg1.0_37010102"), b"Anhang mit eindeutigem Suchbegriff Zwetschgendatschi");
            let second = "/__attach_version1.0_#00000001/";
            cfb.create_storage(second.trim_end_matches('/')).unwrap();
            write(&mut cfb, &format!("{second}__properties_version1.0"), &props(8, &[(PR_ATTACH_METHOD, PT_LONG, 5)]));
            string(&mut cfb, second, PR_DISPLAY_NAME, "Weitergeleitet");
            let inner = format!("{second}__substg1.0_3701000D/");
            cfb.create_storage(inner.trim_end_matches('/')).unwrap();
            write(&mut cfb, &format!("{inner}__properties_version1.0"), &props(24, &[]));
            string(&mut cfb, &inner, PR_SUBJECT, "Ursprüngliche Nachricht");
            string(&mut cfb, &inner, PR_BODY, "Eingebetteter Text mit Kartoffelsalat");
        }
        cfb.flush().unwrap();
        cfb.into_inner().into_inner()
    }

    /// A valid LZFu stream made only of literal runs, plus the end marker.
    pub fn lzfu_literal(raw: &[u8]) -> Vec<u8> {
        let mut body = Vec::new();
        let mut write = RTF_PREBUF.len();
        let mut chunks = raw.chunks(8).peekable();
        loop {
            let chunk = chunks.next().unwrap_or(&[]);
            let last = chunks.peek().is_none();
            if last && chunk.len() < 8 {
                body.push(1u8 << chunk.len());
                body.extend(chunk);
                write = (write + chunk.len()) & 0xFFF;
                body.extend((((write as u16) << 4) as u16).to_be_bytes());
                break;
            }
            body.push(0);
            body.extend(chunk);
            write = (write + chunk.len()) & 0xFFF;
            if last { body.push(1); body.extend((((write as u16) << 4) as u16).to_be_bytes()); break; }
        }
        let mut out = Vec::new();
        out.extend(((body.len() + 12) as u32).to_le_bytes());
        out.extend((raw.len() as u32).to_le_bytes());
        out.extend(0x7546_5A4Cu32.to_le_bytes());
        out.extend(0u32.to_le_bytes());
        out.extend(body);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{fixtures::*, *};

    fn write_temp(bytes: &[u8], name: &str) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        (dir, path)
    }

    #[test]
    fn prebuffer_matches_the_specification_length() {
        assert_eq!(RTF_PREBUF.len(), 207);
    }

    #[test]
    fn filetime_converts_to_utc() {
        assert_eq!(filetime_to_utc(SUBMIT).as_deref(), Some("2024-03-01 09:30:00 UTC"));
        assert_eq!(filetime_to_utc(0), None);
    }

    #[test]
    fn reads_headers_recipients_date_and_plain_body() {
        let (_dir, path) = write_temp(&message(Options { body: Some("Hallo Max,\r\nanbei der Entwurf."), html: None, rtf: None, attachments: false }), "m.msg");
        let doc = extract(&path).unwrap();
        assert!(doc.headings.contains(&"Subject: Quartalsbericht Entwurf".into()), "{:?}", doc.headings);
        assert!(doc.headings.contains(&"From: Erika Muster <erika@example.test>".into()));
        assert!(doc.headings.contains(&"To: Max Beispiel <max@example.test>".into()));
        assert!(doc.headings.contains(&"Cc: Team Kultur <team@example.test>".into()));
        assert!(doc.headings.contains(&"Date: 2024-03-01 09:30:00 UTC".into()));
        assert!(doc.full_text.contains("anbei der Entwurf."));
    }

    #[test]
    fn html_and_compressed_rtf_bodies_are_reduced_to_text() {
        let html = b"<html><body><p>HTML Inhalt &amp; mehr</p><script>nope()</script></body></html>";
        let (_dir, path) = write_temp(&message(Options { body: None, html: Some(html), rtf: None, attachments: false }), "h.msg");
        let doc = extract(&path).unwrap();
        assert!(doc.full_text.contains("HTML Inhalt & mehr") && !doc.full_text.contains("nope"));
        let rtf = br"{\rtf1\ansi\ansicpg1252{\fonttbl{\f0 Arial;}}\f0 Sch\'f6ne Gr\u252?\'dfe\par {\*\htmltag84 <p>}zweite Zeile{\htmlrtf  unsichtbar\htmlrtf0}}";
        let compressed = lzfu_literal(rtf);
        assert_eq!(decompress_rtf(&compressed, 1 << 20).unwrap(), rtf.to_vec());
        let (_dir, path) = write_temp(&message(Options { body: None, html: None, rtf: Some(&compressed), attachments: false }), "r.msg");
        let doc = extract(&path).unwrap();
        assert!(doc.full_text.contains("Schöne Grüße\nzweite Zeile"), "{}", doc.full_text);
        assert!(!doc.full_text.contains("unsichtbar") && !doc.full_text.contains("Arial") && !doc.full_text.contains("<p>"));
    }

    #[test]
    fn attachments_become_container_members() {
        let (_dir, path) = write_temp(&message(Options { body: Some("Siehe Anhang."), html: None, rtf: None, attachments: true }), "a.msg");
        let doc = super::super::container::extract(&path, |ext| matches!(ext, "txt"), |member| super::super::text::extract(member)).unwrap();
        assert_eq!(doc.ext, "msg");
        assert!(doc.own_text.as_deref().unwrap().contains("Siehe Anhang."));
        assert_eq!(doc.members.len(), 2, "{:?}", doc.members.iter().map(|m| &m.entries).collect::<Vec<_>>());
        assert!(doc.members.iter().any(|m| m.entries[0].name == "notizen.txt" && m.document.full_text.contains("Zwetschgendatschi")));
        assert!(doc.members.iter().any(|m| m.entries[0].name == "Weitergeleitet.txt"
            && m.document.full_text.contains("Subject: Ursprüngliche Nachricht") && m.document.full_text.contains("Kartoffelsalat")));
        let standalone = extract(&path).unwrap();
        assert!(standalone.headings.contains(&"Attachment: notizen.txt".into()));
    }

    #[test]
    fn malformed_inputs_fail_without_panicking() {
        let (_dir, path) = write_temp(b"not a compound file", "x.msg");
        assert!(extract(&path).unwrap_err().to_string().contains("Not an Outlook message"));
        let mut truncated = CFB_MAGIC.to_vec();
        truncated.extend([0u8; 600]);
        let (_dir, path) = write_temp(&truncated, "y.msg");
        assert!(extract(&path).is_err());
        assert!(decompress_rtf(b"short", 10).is_err());
        let mut huge = lzfu_literal(b"{\\rtf1 x}");
        huge[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(decompress_rtf(&huge, 1024).is_err());
        assert_eq!(rtf_to_text(b"{{{{\\'zz\\u-1?}"), "\u{ffff}".trim());
    }
}
