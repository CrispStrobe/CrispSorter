//! Bounded XMP packet discovery and parsing, shared by the InDesign (IDML,
//! INDD) and PostScript readers.
//!
//! Only the descriptive Dublin Core / XMP basic properties are read, plus the
//! base64 `xmpGImg:image` thumbnail Adobe applications embed. Properties are
//! matched by their conventional prefixes (`dc`, `xmp`/`xap`, `pdf`,
//! `photoshop`, `xmpGImg`/`xapGImg`), which every Adobe writer uses.

use anyhow::{ensure, Result};
use quick_xml::{events::Event, Reader};

/// One XMP packet is a few kilobytes plus an optional thumbnail; anything
/// larger is not a metadata packet we want to parse.
pub const MAX_PACKET_BYTES: usize = 8 * 1024 * 1024;
const MAX_EVENTS: usize = 500_000;
const MAX_DEPTH: usize = 128;
const MAX_VALUES: usize = 1024;
const MAX_VALUE_BYTES: usize = 64 * 1024;
const MAX_THUMBNAIL_BASE64_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct XmpInfo {
    pub title: Option<String>,
    pub description: Option<String>,
    pub headline: Option<String>,
    pub creators: Vec<String>,
    pub keywords: Vec<String>,
    pub create_date: Option<String>,
    pub modify_date: Option<String>,
    pub creator_tool: Option<String>,
    /// Base64 payloads of `xmpGImg:image` thumbnails (JPEG in practice).
    pub thumbnails: Vec<String>,
}

impl XmpInfo {
    pub fn is_empty(&self) -> bool {
        self.title.is_none() && self.description.is_none() && self.headline.is_none()
            && self.creators.is_empty() && self.keywords.is_empty()
    }

    /// Searchable lines, one labelled property per line.
    pub fn to_text(&self) -> String {
        let mut lines = Vec::new();
        let mut push = |label: &str, value: Option<&str>| {
            if let Some(value) = value.map(str::trim).filter(|v| !v.is_empty()) {
                lines.push(format!("{label}: {value}"));
            }
        };
        push("Title", self.title.as_deref());
        push("Headline", self.headline.as_deref());
        push("Description", self.description.as_deref());
        push("Creator", Some(&self.creators.join("; ")));
        push("Keywords", Some(&self.keywords.join("; ")));
        push("Created", self.create_date.as_deref());
        push("Modified", self.modify_date.as_deref());
        push("Creator tool", self.creator_tool.as_deref());
        lines.join("\n")
    }

    /// The first thumbnail, decoded. Thumbnails that are not JPEG/PNG data
    /// are ignored rather than handed to an image decoder.
    pub fn thumbnail_image(&self) -> Option<(Vec<u8>, &'static str)> {
        use base64::Engine;
        self.thumbnails.iter().find_map(|encoded| {
            // Adobe writes the base64 with `&#xA;` line breaks.
            let compact: String = encoded.chars().filter(|c| !c.is_whitespace()).collect();
            let bytes = base64::engine::general_purpose::STANDARD.decode(compact).ok()?;
            if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) { Some((bytes, "jpg")) }
            else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") { Some((bytes, "png")) }
            else { None }
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Prop { Title, Description, Headline, Creator, Subject, Keywords, CreateDate, ModifyDate, CreatorTool, Thumbnail }

fn prop_for(name: &[u8]) -> Option<Prop> {
    let (prefix, local) = match name.iter().position(|&b| b == b':') {
        Some(i) => (&name[..i], &name[i + 1..]),
        None => return None,
    };
    Some(match (prefix, local) {
        (b"dc", b"title") => Prop::Title,
        (b"dc", b"description") => Prop::Description,
        (b"dc", b"creator") => Prop::Creator,
        (b"dc", b"subject") => Prop::Subject,
        (b"pdf", b"Keywords") => Prop::Keywords,
        (b"photoshop", b"Headline") => Prop::Headline,
        (b"xmp" | b"xap", b"CreateDate") => Prop::CreateDate,
        (b"xmp" | b"xap", b"ModifyDate") => Prop::ModifyDate,
        (b"xmp" | b"xap", b"CreatorTool") => Prop::CreatorTool,
        (b"xmpGImg" | b"xapGImg", b"image") => Prop::Thumbnail,
        _ => return None,
    })
}

fn store(info: &mut XmpInfo, prop: Prop, value: String, values: &mut usize) {
    let value = if prop == Prop::Thumbnail { value } else { value.split_whitespace().collect::<Vec<_>>().join(" ") };
    if value.is_empty() || *values >= MAX_VALUES {
        return;
    }
    *values += 1;
    let first = |slot: &mut Option<String>| { if slot.is_none() { *slot = Some(value.clone()); } };
    match prop {
        Prop::Title => first(&mut info.title),
        Prop::Description => first(&mut info.description),
        Prop::Headline => first(&mut info.headline),
        Prop::CreateDate => first(&mut info.create_date),
        Prop::ModifyDate => first(&mut info.modify_date),
        Prop::CreatorTool => first(&mut info.creator_tool),
        Prop::Creator => if !info.creators.contains(&value) { info.creators.push(value) },
        Prop::Subject => if !info.keywords.contains(&value) { info.keywords.push(value) },
        Prop::Keywords => {
            for keyword in value.split([',', ';']).map(str::trim).filter(|k| !k.is_empty()) {
                if !info.keywords.iter().any(|k| k == keyword) { info.keywords.push(keyword.to_owned()); }
            }
        }
        Prop::Thumbnail => if value.len() <= MAX_THUMBNAIL_BASE64_BYTES { info.thumbnails.push(value) },
    }
}

/// Parse one packet (`<x:xmpmeta>` or bare `<rdf:RDF>`). Values are taken
/// from element text and from the attribute shorthand alike.
pub fn parse(xml: &[u8]) -> Result<XmpInfo> {
    ensure!(xml.len() <= MAX_PACKET_BYTES, "XMP packet exceeds the 8 MiB limit");
    let mut reader = Reader::from_reader(xml);
    let mut buffer = Vec::new();
    let mut info = XmpInfo::default();
    let mut active: Option<(Prop, usize)> = None;
    let mut text = String::new();
    let (mut depth, mut events, mut values) = (0usize, 0usize, 0usize);
    loop {
        events += 1;
        ensure!(events <= MAX_EVENTS, "XMP event limit exceeded");
        let event = reader.read_event_into(&mut buffer)?;
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let is_start = matches!(event, Event::Start(_));
                let name = e.name();
                // Attribute shorthand: <rdf:Description xmp:CreatorTool="…"/>.
                for attribute in e.attributes().flatten() {
                    if let Some(prop) = prop_for(attribute.key.as_ref()) {
                        if let Ok(value) = attribute.unescape_value() {
                            if value.len() <= MAX_VALUE_BYTES || prop == Prop::Thumbnail {
                                store(&mut info, prop, value.into_owned(), &mut values);
                            }
                        }
                    }
                }
                if is_start {
                    depth += 1;
                    ensure!(depth <= MAX_DEPTH, "XMP nesting limit exceeded");
                    if active.is_none() {
                        if let Some(prop) = prop_for(name.as_ref()) { active = Some((prop, depth)); text.clear(); }
                    } else if name.as_ref() == b"rdf:li" {
                        text.clear();
                    }
                }
            }
            Event::Text(ref e) if active.is_some() => {
                if let Ok(value) = e.xml_content() { push_bounded(&mut text, &value, active)?; }
            }
            Event::GeneralRef(ref reference) if active.is_some() => {
                let mut value = String::new();
                if let Ok(Some(character)) = reference.resolve_char_ref() { value.push(character); }
                else if let Ok(name) = reference.decode() {
                    if let Some(resolved) = quick_xml::escape::resolve_xml_entity(&name) { value.push_str(resolved); }
                }
                push_bounded(&mut text, &value, active)?;
            }
            Event::CData(ref e) if active.is_some() => {
                if let Ok(value) = e.decode() { push_bounded(&mut text, &value, active)?; }
            }
            Event::End(ref e) => {
                if let Some((prop, prop_depth)) = active {
                    if e.name().as_ref() == b"rdf:li" || depth == prop_depth {
                        store(&mut info, prop, std::mem::take(&mut text), &mut values);
                    }
                    if depth == prop_depth { active = None; }
                }
                depth = depth.saturating_sub(1);
            }
            Event::DocType(_) => anyhow::bail!("XMP packets must not declare a document type"),
            Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }
    Ok(info)
}

fn push_bounded(text: &mut String, value: &str, active: Option<(Prop, usize)>) -> Result<()> {
    let limit = if matches!(active, Some((Prop::Thumbnail, _))) { MAX_THUMBNAIL_BASE64_BYTES } else { MAX_VALUE_BYTES };
    ensure!(text.len() + value.len() <= limit, "XMP property value exceeds its byte limit");
    text.push_str(value);
    Ok(())
}

/// Byte ranges of every `<x:xmpmeta …>…</x:xmpmeta>` packet in `bytes`, in
/// file order, at most `max_packets`. Packets larger than
/// [`MAX_PACKET_BYTES`] are skipped.
pub fn find_packets(bytes: &[u8], max_packets: usize) -> Vec<std::ops::Range<usize>> {
    const OPEN: &[u8] = b"<x:xmpmeta";
    const CLOSE: &[u8] = b"</x:xmpmeta>";
    let mut found = Vec::new();
    let mut at = 0;
    while found.len() < max_packets {
        let Some(start) = find(&bytes[at..], OPEN).map(|i| at + i) else { break };
        let window_end = bytes.len().min(start + MAX_PACKET_BYTES);
        match find(&bytes[start..window_end], CLOSE) {
            Some(len) => {
                let end = start + len + CLOSE.len();
                found.push(start..end);
                at = end;
            }
            None => at = start + OPEN.len(),
        }
    }
    found
}

pub(crate) fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    let first = needle[0];
    let mut offset = 0;
    while let Some(i) = haystack[offset..=haystack.len() - needle.len()].iter().position(|&b| b == first) {
        let at = offset + i;
        if &haystack[at..at + needle.len()] == needle {
            return Some(at);
        }
        offset = at + 1;
    }
    None
}

#[cfg(test)]
pub(crate) fn sample_packet(title: &str, thumbnail_base64: Option<&str>) -> String {
    let thumbnail = thumbnail_base64.map(|data| format!(
        "<xmp:Thumbnails><rdf:Alt><rdf:li rdf:parseType=\"Resource\"><xmpGImg:format>JPEG</xmpGImg:format>\
         <xmpGImg:image>{data}</xmpGImg:image></rdf:li></rdf:Alt></xmp:Thumbnails>")).unwrap_or_default();
    format!("<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
        <rdf:Description rdf:about=\"\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\" \
        xmlns:xmpGImg=\"http://ns.adobe.com/xap/1.0/g/img/\" xmp:CreatorTool=\"Adobe InDesign 19.0 (Windows)\" xmp:CreateDate=\"2024-03-01T10:00:00+01:00\">\
        <dc:title><rdf:Alt><rdf:li xml:lang=\"x-default\">{title}</rdf:li></rdf:Alt></dc:title>\
        <dc:creator><rdf:Seq><rdf:li>Erika Muster</rdf:li><rdf:li>Max Beispiel</rdf:li></rdf:Seq></dc:creator>\
        <dc:subject><rdf:Bag><rdf:li>Jahresbericht</rdf:li><rdf:li>Bildung &amp; Kultur</rdf:li></rdf:Bag></dc:subject>\
        <dc:description><rdf:Alt><rdf:li xml:lang=\"x-default\">Programmheft für den Herbst</rdf:li></rdf:Alt></dc:description>\
        {thumbnail}</rdf:Description></rdf:RDF></x:xmpmeta>")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_element_and_attribute_properties() {
        let info = parse(sample_packet("Herbstprogramm 2024", Some("/9j/4AAQ&#xA;SkZJRg==")).as_bytes()).unwrap();
        assert_eq!(info.title.as_deref(), Some("Herbstprogramm 2024"));
        assert_eq!(info.creators, ["Erika Muster", "Max Beispiel"]);
        assert_eq!(info.keywords, ["Jahresbericht", "Bildung & Kultur"]);
        assert_eq!(info.creator_tool.as_deref(), Some("Adobe InDesign 19.0 (Windows)"));
        assert_eq!(info.create_date.as_deref(), Some("2024-03-01T10:00:00+01:00"));
        assert_eq!(info.thumbnails.len(), 1);
        let (bytes, ext) = info.thumbnail_image().unwrap();
        assert_eq!((ext, &bytes[..3]), ("jpg", &[0xFF, 0xD8, 0xFF][..]));
        let text = info.to_text();
        assert!(text.contains("Title: Herbstprogramm 2024") && text.contains("Keywords: Jahresbericht; Bildung & Kultur"));
    }

    #[test]
    fn finds_every_packet_and_skips_unterminated_ones() {
        let packet = sample_packet("A", None);
        let data = format!("binary\0\0{packet}junk<x:xmpmeta unterminated {packet}");
        let ranges = find_packets(data.as_bytes(), 8);
        assert_eq!(ranges.len(), 2);
        assert!(parse(&data.as_bytes()[ranges[1].clone()]).unwrap().title.is_some());
    }

    #[test]
    fn rejects_doctype_and_oversized_values() {
        assert!(parse(b"<!DOCTYPE x [<!ENTITY a 'b'>]><x:xmpmeta/>").is_err());
        let huge = format!("<x:xmpmeta><dc:title>{}</dc:title></x:xmpmeta>", "a".repeat(MAX_VALUE_BYTES + 1));
        assert!(parse(huge.as_bytes()).is_err());
    }
}
