//! PostScript and Encapsulated PostScript (`.ps`, `.eps`, `.epsf`, `.epsi`).
//!
//! Three bounded passes, none of which interprets PostScript:
//! 1. DSC header comments: `%%Title`, `%%Creator`, `%%For`, `%%CreationDate`.
//! 2. Strings handed to show operators (`(text) show`, `[(Te) 40 (xt)] TJ`,
//!    and procedures defined as wrappers around `show`). Long lines without
//!    blanks (hex/ASCII85 image data), `%%BeginBinary`/`%%BeginData` and
//!    thumbnail sections are skipped; strings that do not decode to mostly
//!    printable text (re-encoded or subset fonts) are dropped.
//! 3. The DOS EPS binary header (`C5 D0 D3 C6`) locates the PostScript
//!    section and an optional TIFF preview; with OCR enabled the preview goes
//!    through the regular image OCR path. WMF previews are not rendered.
//!    XMP packets embedded in the PostScript add title/creator metadata.
//!
//! Text recovered this way is best effort: fonts with custom encodings and
//! text converted to outlines yield nothing, and the reader says so with an
//! `extraction:metadata-only` tag when only header metadata was found.

use anyhow::{ensure, Context, Result};
use std::{collections::HashSet, io::Read, path::Path, time::{Duration, Instant}};

use super::{indd::PreviewOcr, xmp, ExtractedDocument};

pub const EPS_EXTS: &[&str] = &["eps", "epsf", "epsi", "ps"];

const MAX_SOURCE_BYTES: u64 = 256 * 1024 * 1024;
const MAX_POSTSCRIPT_BYTES: usize = 64 * 1024 * 1024;
const MAX_TEXT_BYTES: usize = 4 * 1024 * 1024;
const MAX_PREVIEW_BYTES: usize = 32 * 1024 * 1024;
const MAX_STRING_BYTES: usize = 64 * 1024;
const MAX_DATA_LINE: usize = 160;
const PARSE_TIME: Duration = Duration::from_secs(20);
const DOS_EPS_MAGIC: [u8; 4] = [0xC5, 0xD0, 0xD3, 0xC6];

/// Operators that paint the string(s) before them.
const SHOW_OPERATORS: &[&str] = &[
    "show", "ashow", "widthshow", "awidthshow", "xshow", "yshow", "xyshow", "kshow", "cshow",
    // PDF-style operators used by Illustrator/Acrobat-produced PostScript.
    "Tj", "TJ", "Tx", "TX", "'", "\"",
];

pub fn extract(path: &Path, ocr: Option<PreviewOcr<'_>>) -> Result<ExtractedDocument> {
    let file = std::fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    ensure!(file.metadata()?.len() <= MAX_SOURCE_BYTES, "PostScript source exceeds the 256 MiB limit");
    let mut bytes = Vec::new();
    file.take(MAX_SOURCE_BYTES + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= MAX_SOURCE_BYTES, "PostScript source grew beyond the 256 MiB limit");
    extract_bytes(&bytes, ocr)
}

pub fn extract_bytes(bytes: &[u8], ocr: Option<PreviewOcr<'_>>) -> Result<ExtractedDocument> {
    let sections = split_sections(bytes)?;
    let postscript = &sections.postscript[..sections.postscript.len().min(MAX_POSTSCRIPT_BYTES)];
    ensure!(postscript.starts_with(b"%!"), "Not a PostScript file (missing %! header)");

    let mut doc = ExtractedDocument { ext: "eps".into(), ..Default::default() };
    let dsc = dsc_comments(postscript);
    for (label, value) in &dsc {
        doc.full_text.push_str(&format!("{label}: {value}\n"));
    }
    if let Some((_, title)) = dsc.iter().find(|(label, _)| *label == "Title") { doc.headings.push(title.clone()); }
    if let Some(info) = xmp::find_packets(postscript, 4).into_iter().find_map(|range| xmp::parse(&postscript[range]).ok()) {
        let text = info.to_text();
        if !text.is_empty() { doc.full_text.push_str(&text); doc.full_text.push('\n'); }
    }

    let shown = shown_text(postscript, Instant::now() + PARSE_TIME)?;
    let has_body = !shown.trim().is_empty();
    if has_body {
        doc.full_text.push('\n');
        doc.full_text.push_str(&shown);
        doc.full_text.push('\n');
    }
    if sections.truncated { doc.tags.push("extraction:postscript-truncated".into()); }

    if let (Some(ocr), Some(tiff)) = (ocr, sections.tiff_preview) {
        match ocr(tiff, "tif") {
            Ok(text) if !text.trim().is_empty() => {
                doc.full_text.push_str("\nPreview OCR:\n");
                doc.full_text.push_str(text.trim());
                doc.full_text.push('\n');
                doc.tags.push("extraction:preview-ocr".into());
            }
            Ok(_) => {}
            Err(error) => {
                eprintln!("[eps] preview OCR failed: {error:#}");
                doc.tags.push("extraction:preview-ocr-failed".into());
            }
        }
    }
    if !has_body && !doc.tags.iter().any(|t| t == "extraction:preview-ocr") {
        doc.tags.push("extraction:metadata-only".into());
    }
    ensure!(!doc.full_text.trim().is_empty(), "PostScript file has no DSC metadata and no readable text; indexed as file metadata only");
    Ok(doc)
}

struct Sections<'a> {
    postscript: &'a [u8],
    tiff_preview: Option<&'a [u8]>,
    truncated: bool,
}

fn le32(bytes: &[u8], at: usize) -> usize {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
}

/// DOS EPS binary header: PostScript, WMF and TIFF sections by offset/length.
fn split_sections(bytes: &[u8]) -> Result<Sections<'_>> {
    if !bytes.starts_with(&DOS_EPS_MAGIC) {
        return Ok(Sections { postscript: bytes, tiff_preview: None, truncated: bytes.len() > MAX_POSTSCRIPT_BYTES });
    }
    ensure!(bytes.len() >= 30, "DOS EPS header is truncated");
    let section = |offset: usize, length: usize| -> Option<&[u8]> {
        (length > 0 && offset >= 30).then(|| bytes.get(offset..offset.checked_add(length)?)).flatten()
    };
    let postscript = section(le32(bytes, 4), le32(bytes, 8)).context("DOS EPS PostScript section lies outside the file")?;
    let tiff = section(le32(bytes, 20), le32(bytes, 24))
        .filter(|tiff| tiff.len() <= MAX_PREVIEW_BYTES && (tiff.starts_with(b"II*\0") || tiff.starts_with(b"MM\0*")));
    Ok(Sections { postscript, tiff_preview: tiff, truncated: postscript.len() > MAX_POSTSCRIPT_BYTES })
}

fn latin1(bytes: &[u8]) -> String {
    encoding_rs::WINDOWS_1252.decode_without_bom_handling(bytes).0.into_owned()
}

/// Header comments up to `%%EndComments` (or the first non-comment line).
fn dsc_comments(postscript: &[u8]) -> Vec<(&'static str, String)> {
    const KEYS: &[(&str, &str)] = &[("%%Title:", "Title"), ("%%Creator:", "Creator"), ("%%For:", "For"), ("%%CreationDate:", "Created")];
    let mut found: Vec<(&'static str, String)> = Vec::new();
    for line in postscript.split(|&b| b == b'\n' || b == b'\r').take(400) {
        if line.starts_with(b"%%EndComments") { break; }
        if line.is_empty() { continue; }
        if !line.starts_with(b"%") { break; }
        for (prefix, label) in KEYS {
            if let Some(value) = line.strip_prefix(prefix.as_bytes()) {
                let value = dsc_value(value);
                if !value.is_empty() && !found.iter().any(|(l, _)| l == label) { found.push((label, value)); }
            }
        }
    }
    found
}

/// DSC values are bare text or a PostScript string literal.
fn dsc_value(raw: &[u8]) -> String {
    let raw = raw.trim_ascii();
    let value = if raw.starts_with(b"(") {
        let mut lexer = Lexer { bytes: raw, at: 0 };
        match lexer.next_token() { Some(Token::Str(bytes)) => latin1(&bytes), _ => latin1(raw) }
    } else { latin1(raw) };
    value.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(1024).collect()
}

#[derive(Debug, PartialEq)]
enum Token {
    Str(Vec<u8>),
    Name(Vec<u8>),     // executable name
    Literal(Vec<u8>),  // /name
    Number,
    ArrayOpen,
    ArrayClose,
    ProcOpen,
    ProcClose,
    Other,
}

struct Lexer<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Lexer<'_> {
    fn skip_line(&mut self) {
        while self.at < self.bytes.len() && self.bytes[self.at] != b'\n' && self.bytes[self.at] != b'\r' { self.at += 1; }
    }

    fn line_starting_here(&self) -> &[u8] {
        let rest = &self.bytes[self.at..];
        &rest[..rest.iter().position(|&b| b == b'\n' || b == b'\r').unwrap_or(rest.len())]
    }

    fn next_token(&mut self) -> Option<Token> {
        loop {
            let byte = *self.bytes.get(self.at)?;
            let line_start = self.at == 0 || matches!(self.bytes[self.at - 1], b'\n' | b'\r');
            if line_start {
                let line = self.line_starting_here();
                // Encoded image data: long runs without blanks, or raw binary.
                let blank_free = line.len() > MAX_DATA_LINE && !line.iter().any(|b| *b == b' ' || *b == b'\t');
                if blank_free || line.iter().any(|&b| b < 0x09 || (0x0E..0x20).contains(&b)) {
                    self.skip_line();
                    continue;
                }
                if line.starts_with(b"%%BeginBinary") || line.starts_with(b"%%BeginData") || line.starts_with(b"%%BeginPreview")
                    || line.starts_with(b"%AI7_Thumbnail") || line.starts_with(b"%%BeginPhotoshop") || line.starts_with(b"%BeginPhotoshop") {
                    let end: &[&[u8]] = match line {
                        l if l.starts_with(b"%%BeginBinary") => &[b"%%EndBinary"],
                        l if l.starts_with(b"%%BeginPreview") => &[b"%%EndPreview"],
                        l if l.starts_with(b"%AI7_Thumbnail") => &[b"%%EndData", b"%AI7_EndThumbnail"],
                        l if l.contains(&b'P') && l.windows(9).any(|w| w == b"Photoshop") => &[b"%EndPhotoshop", b"%%EndPhotoshop"],
                        _ => &[b"%%EndData"],
                    };
                    let rest = &self.bytes[self.at..];
                    let skip = end.iter().filter_map(|marker| xmp::find(rest, marker)).min();
                    match skip {
                        Some(offset) => { self.at += offset; self.skip_line(); }
                        None => { self.at = self.bytes.len(); }
                    }
                    continue;
                }
            }
            match byte {
                b'%' => { self.skip_line(); }
                b' ' | b'\t' | b'\r' | b'\n' | b'\x0c' | b'\0' => self.at += 1,
                b'(' => return Some(self.string()),
                b'<' if self.bytes.get(self.at + 1) == Some(&b'<') => { self.at += 2; return Some(Token::Other); }
                b'<' if self.bytes.get(self.at + 1) == Some(&b'~') => {
                    // ASCII85 literal: skip to `~>`.
                    let end = xmp::find(&self.bytes[self.at..], b"~>").map(|i| self.at + i + 2).unwrap_or(self.bytes.len());
                    self.at = end;
                    return Some(Token::Other);
                }
                b'<' => return Some(self.hex_string()),
                b'>' => { self.at += if self.bytes.get(self.at + 1) == Some(&b'>') { 2 } else { 1 }; return Some(Token::Other); }
                b'[' => { self.at += 1; return Some(Token::ArrayOpen); }
                b']' => { self.at += 1; return Some(Token::ArrayClose); }
                b'{' => { self.at += 1; return Some(Token::ProcOpen); }
                b'}' => { self.at += 1; return Some(Token::ProcClose); }
                b')' => { self.at += 1; return Some(Token::Other); }
                b'/' => {
                    self.at += 1;
                    let name = self.regular();
                    return Some(Token::Literal(name));
                }
                _ => {
                    let word = self.regular();
                    if word.is_empty() { self.at += 1; return Some(Token::Other); }
                    let numeric = word.iter().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'+' | b'e' | b'E' | b'#'))
                        && word.iter().any(u8::is_ascii_digit);
                    return Some(if numeric { Token::Number } else { Token::Name(word) });
                }
            }
        }
    }

    fn regular(&mut self) -> Vec<u8> {
        let start = self.at;
        while let Some(&b) = self.bytes.get(self.at) {
            if b.is_ascii_whitespace() || b"()<>[]{}/%".contains(&b) || b == 0 { break; }
            self.at += 1;
        }
        self.bytes[start..self.at].to_vec()
    }

    fn string(&mut self) -> Token {
        self.at += 1;
        let mut out = Vec::new();
        let mut depth = 1usize;
        while let Some(&b) = self.bytes.get(self.at) {
            self.at += 1;
            match b {
                b'\\' => {
                    let Some(&next) = self.bytes.get(self.at) else { break };
                    self.at += 1;
                    match next {
                        b'n' => out.push(b'\n'), b'r' => out.push(b'\r'), b't' => out.push(b'\t'),
                        b'b' => out.push(8), b'f' => out.push(12),
                        b'\r' => { if self.bytes.get(self.at) == Some(&b'\n') { self.at += 1; } }
                        b'\n' => {}
                        b'0'..=b'7' => {
                            let mut value = (next - b'0') as u32;
                            for _ in 0..2 {
                                match self.bytes.get(self.at) { Some(&d @ b'0'..=b'7') => { value = value * 8 + (d - b'0') as u32; self.at += 1; } _ => break }
                            }
                            out.push(value as u8);
                        }
                        other => out.push(other),
                    }
                }
                b'(' => { depth += 1; out.push(b); }
                b')' => { depth -= 1; if depth == 0 { break; } out.push(b); }
                _ => out.push(b),
            }
            if out.len() > MAX_STRING_BYTES { return Token::Other; }
        }
        Token::Str(out)
    }

    fn hex_string(&mut self) -> Token {
        self.at += 1;
        let mut digits = Vec::new();
        while let Some(&b) = self.bytes.get(self.at) {
            self.at += 1;
            if b == b'>' { break; }
            if b.is_ascii_hexdigit() { digits.push(b); } else if !b.is_ascii_whitespace() { return Token::Other; }
            if digits.len() > MAX_STRING_BYTES * 2 { return Token::Other; }
        }
        if digits.len() % 2 == 1 { digits.push(b'0'); }
        Token::Str(digits.chunks(2).filter_map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()).collect())
    }
}

/// Plausible text: mostly letters, digits, punctuation and spaces.
fn readable(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() { return None; }
    let text = latin1(bytes);
    let total = text.chars().count();
    let good = text.chars().filter(|c| c.is_alphanumeric() || c.is_whitespace() || c.is_ascii_punctuation() || "–—„“”‚‘’«»€§°".contains(*c)).count();
    (good * 10 >= total * 9 && text.chars().any(char::is_alphanumeric)).then_some(text)
}

fn shown_text(postscript: &[u8], deadline: Instant) -> Result<String> {
    let mut lexer = Lexer { bytes: postscript, at: 0 };
    let mut show_ops: HashSet<Vec<u8>> = SHOW_OPERATORS.iter().map(|op| op.as_bytes().to_vec()).collect();
    let mut out = String::new();
    // Operands seen since the last operator: strings outside arrays, and the
    // strings of the most recent array (for TJ / xshow-style operators).
    let mut pending: Vec<Vec<u8>> = Vec::new();
    let mut array: Option<Vec<Vec<u8>>> = None;
    let mut last_array: Vec<Vec<u8>> = Vec::new();
    // `/name {` … `}` procedure bodies that call a show operator.
    let mut definition: Option<(Vec<u8>, usize, bool)> = None;
    let mut last_literal: Option<Vec<u8>> = None;
    let mut proc_depth = 0usize;
    let mut tokens = 0usize;
    while let Some(token) = lexer.next_token() {
        tokens += 1;
        if tokens % 65_536 == 0 { ensure!(Instant::now() < deadline, "PostScript text scan exceeded its time limit"); }
        match token {
            Token::Str(bytes) => match array.as_mut() { Some(items) => items.push(bytes), None => pending.push(bytes) },
            Token::ArrayOpen => array = Some(Vec::new()),
            Token::ArrayClose => { last_array = array.take().unwrap_or_default(); }
            Token::Literal(name) => { last_literal = Some(name); pending.clear(); }
            Token::ProcOpen => {
                proc_depth += 1;
                if definition.is_none() { if let Some(name) = last_literal.take() { definition = Some((name, proc_depth, false)); } }
                pending.clear();
            }
            Token::ProcClose => {
                if let Some((name, depth, shows)) = definition.take() {
                    if depth == proc_depth { if shows { show_ops.insert(name); } } else { definition = Some((name, depth, shows)); }
                }
                proc_depth = proc_depth.saturating_sub(1);
                pending.clear();
            }
            Token::Name(name) => {
                if show_ops.contains(&name) {
                    if let Some((_, _, shows)) = definition.as_mut() { *shows = true; }
                    if proc_depth == 0 {
                        let pieces: Vec<Vec<u8>> = if matches!(name.as_slice(), b"TJ" | b"xshow" | b"yshow" | b"xyshow") && pending.is_empty() {
                            std::mem::take(&mut last_array)
                        } else {
                            // `kshow` takes a procedure and one string; others one string.
                            pending.pop().into_iter().collect()
                        };
                        let joined: Vec<u8> = pieces.concat();
                        if let Some(text) = readable(&joined) {
                            let text = text.replace(['\r', '\n'], " ");
                            ensure!(out.len() + text.len() < MAX_TEXT_BYTES, "PostScript extracted text exceeds the 4 MiB limit");
                            if !out.is_empty() && !out.ends_with([' ', '\n']) && !text.starts_with(' ') { out.push(' '); }
                            out.push_str(&text);
                        }
                    }
                } else if matches!(name.as_slice(), b"showpage" | b"T*" | b"Td" | b"TD" | b"Tm" | b"ET") && !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                pending.clear();
                last_literal = None;
            }
            Token::Number => {}
            Token::Other => pending.clear(),
        }
    }
    Ok(out.lines().map(str::trim).filter(|line| !line.is_empty()).collect::<Vec<_>>().join("\n"))
}

#[cfg(test)]
pub(crate) fn synthetic_eps(tiff_preview: Option<&[u8]>) -> Vec<u8> {
    let postscript = b"%!PS-Adobe-3.0 EPSF-3.0\n%%Title: (Plakat Sommerfest)\n%%Creator: Synthetic Writer 1.0\n%%For: Erika Muster\n%%CreationDate: 2024-06-01\n%%BoundingBox: 0 0 595 842\n%%EndComments\n\
/F { findfont exch scalefont setfont } bind def\n/S { moveto show } bind def\n%%BeginData: 4 Hex Lines\n4142434445464748494a4b4c4d4e4f505152535455565758595a4142434445464748494a4b4c4d4e4f505152535455565758595a4142434445464748494a4b4c4d4e4f505152535455565758595a4142434445464748494a4b4c\n%%EndData\n\
12 /Helvetica F\n(Sommerfest im Park) 72 700 S\n(Eintritt frei \\(Spenden willkommen\\)) 72 680 S\n72 660 moveto (Gr\\374\\337e an alle) show\nBT [(Pro) -20 (gramm)] TJ ET\n\
(\\001\\002\\003\\004) show\nimage\nshowpage\n%%EOF\n".to_vec();
    let Some(tiff) = tiff_preview else { return postscript };
    let mut out = DOS_EPS_MAGIC.to_vec();
    let ps_offset = 30u32;
    let tiff_offset = ps_offset + postscript.len() as u32;
    for value in [ps_offset, postscript.len() as u32, 0, 0, tiff_offset, tiff.len() as u32] { out.extend(value.to_le_bytes()); }
    out.extend([0xFF, 0xFF]);
    out.extend(&postscript);
    out.extend(tiff);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_dsc_comments_and_shown_strings() {
        let doc = extract_bytes(&synthetic_eps(None), None).unwrap();
        assert!(doc.full_text.contains("Title: Plakat Sommerfest"), "{}", doc.full_text);
        assert!(doc.full_text.contains("Creator: Synthetic Writer 1.0"));
        assert!(doc.full_text.contains("For: Erika Muster"));
        assert!(doc.full_text.contains("Sommerfest im Park"));
        assert!(doc.full_text.contains("Eintritt frei (Spenden willkommen)"));
        assert!(doc.full_text.contains("Grüße an alle"));
        assert!(doc.full_text.contains("Programm"));
        assert!(!doc.full_text.contains("ABCDEF"), "hex data must be skipped");
        assert_eq!(doc.headings, ["Plakat Sommerfest"]);
        assert!(!doc.tags.contains(&"extraction:metadata-only".into()));
    }

    #[test]
    fn dos_eps_preview_goes_to_ocr_and_postscript_section_is_read() {
        let mut tiff = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageLuma8(image::GrayImage::from_pixel(4, 4, image::Luma([255])))
            .write_to(&mut tiff, image::ImageFormat::Tiff).unwrap();
        let tiff = tiff.into_inner();
        let calls = std::cell::Cell::new(0);
        let ocr = |bytes: &[u8], ext: &'static str| { assert_eq!(ext, "tif"); assert!(bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*")); calls.set(calls.get() + 1); Ok("VORSCHAU".to_string()) };
        let doc = extract_bytes(&synthetic_eps(Some(&tiff)), Some(&ocr)).unwrap();
        assert_eq!(calls.get(), 1);
        assert!(doc.full_text.contains("Sommerfest im Park") && doc.full_text.contains("Preview OCR:\nVORSCHAU"));
        let without = extract_bytes(&synthetic_eps(Some(&tiff)), None).unwrap();
        assert!(!without.full_text.contains("VORSCHAU"));
    }

    #[test]
    fn metadata_only_and_malformed_inputs_fail_or_label_cleanly() {
        let doc = extract_bytes(b"%!PS-Adobe-3.0\n%%Title: Nur Kopf\n%%EndComments\n0 0 moveto 10 10 lineto stroke\n", None).unwrap();
        assert!(doc.tags.contains(&"extraction:metadata-only".into()));
        assert!(extract_bytes(b"GIF89a", None).is_err());
        assert!(extract_bytes(b"%!PS\n", None).is_err());
        // Header pointing outside the file.
        let mut bad = DOS_EPS_MAGIC.to_vec();
        for value in [30u32, 1_000_000, 0, 0, 0, 0] { bad.extend(value.to_le_bytes()); }
        bad.extend([0, 0]);
        assert!(extract_bytes(&bad, None).is_err());
        // Unterminated string and stray delimiters never panic.
        let _ = extract_bytes(b"%!PS\n(unterminated \\", None);
        let _ = extract_bytes(b"%!PS\n<<< >> ] } ) <~ abc", None);
    }
}
