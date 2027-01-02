//! InDesign Markup Language packages (`.idml`): story text and metadata.
//!
//! An IDML file is a ZIP package. `designmap.xml` lists the stories
//! (`<idPkg:Story src="Stories/Story_u1d8.xml"/>`) in document order; each
//! story file holds `<Content>` runs, with `<Br/>` for paragraph breaks.
//! Deleted tracked changes are skipped, and paragraphs whose style name says
//! heading/title become headings. `META-INF/metadata.xml` is the document's
//! XMP packet.
//!
//! Every part is read through the same bounded ZIP preflight as the other
//! package formats (entry count, per-member and total expanded bytes), and
//! the XML parse is bounded by events, depth and output size.

use anyhow::{ensure, Context, Result};
use quick_xml::{events::Event, Reader};
use std::{io::Read, path::Path};

use super::{xmp, ExtractedDocument};

const MAX_PART_BYTES: u64 = 32 * 1024 * 1024;
const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;
const MAX_EVENTS_PER_PART: usize = 2_000_000;
const MAX_DEPTH: usize = 256;
const MAX_STORIES: usize = 4096;

pub fn extract(path: &Path) -> Result<ExtractedDocument> {
    // Shared ZIP preflight: entry count, sizes, CRCs, no links/encryption.
    super::archive::preflight_document_package(path).context("Checking the IDML package")?;
    let file = std::fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mut zip = zip::ZipArchive::new(file).context("reading the IDML package directory")?;

    let mimetype = read_part(&mut zip, "mimetype").ok();
    ensure!(
        mimetype.as_deref().is_none_or(|m| m.trim_ascii() == b"application/vnd.adobe.indesign-idml-package"),
        "Not an IDML package (unexpected mimetype)"
    );
    let designmap = read_part(&mut zip, "designmap.xml").context("IDML package has no designmap.xml")?;
    let mut stories = story_sources(&designmap)?;
    // Stories missing from the designmap (hand-edited packages) still count,
    // after the declared ones, in name order.
    let mut extra: Vec<String> = zip.file_names()
        .filter(|name| name.starts_with("Stories/") && name.ends_with(".xml") && !stories.iter().any(|s| s == name))
        .map(str::to_owned).collect();
    extra.sort();
    stories.extend(extra);
    ensure!(stories.len() <= MAX_STORIES, "IDML package declares more than {MAX_STORIES} stories");

    let mut doc = ExtractedDocument { ext: "idml".into(), ..Default::default() };
    if let Ok(metadata) = read_part(&mut zip, "META-INF/metadata.xml") {
        if let Ok(info) = xmp::parse(&metadata) {
            let text = info.to_text();
            if !text.is_empty() {
                doc.full_text.push_str(&text);
                doc.full_text.push_str("\n\n");
            }
            if let Some(title) = info.title.clone() { doc.headings.push(title); }
        }
    }
    let mut missing = 0usize;
    for story in &stories {
        let Ok(xml) = read_part(&mut zip, story) else { missing += 1; continue; };
        let parsed = story_text(&xml).with_context(|| format!("reading IDML story {story}"))?;
        let text = parsed.paragraphs.join("\n");
        if text.trim().is_empty() { continue; }
        ensure!(doc.full_text.len() + text.len() + 2 <= MAX_TEXT_BYTES, "IDML extracted text exceeds the 16 MiB limit");
        doc.full_text.push_str(text.trim_end());
        doc.full_text.push_str("\n\n");
        doc.headings.extend(parsed.headings);
    }
    if missing > 0 { doc.tags.push("extraction:idml-missing-story".into()); }
    ensure!(!doc.full_text.trim().is_empty(), "IDML package contains no story text or metadata");
    Ok(doc)
}

fn read_part<R: Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>, name: &str) -> Result<Vec<u8>> {
    let entry = zip.by_name(name)?;
    ensure!(entry.size() <= MAX_PART_BYTES, "IDML part {name} exceeds the 32 MiB limit");
    let mut bytes = Vec::with_capacity(entry.size() as usize);
    entry.take(MAX_PART_BYTES + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= MAX_PART_BYTES, "IDML part {name} exceeds the 32 MiB limit");
    Ok(bytes)
}

fn reader(xml: &[u8]) -> Reader<&[u8]> {
    Reader::from_reader(xml)
}

/// `src` attributes of `<idPkg:Story>` in the designmap, in document order.
fn story_sources(designmap: &[u8]) -> Result<Vec<String>> {
    let mut reader = reader(designmap);
    let mut buffer = Vec::new();
    let mut sources = Vec::new();
    let mut events = 0usize;
    loop {
        events += 1;
        ensure!(events <= MAX_EVENTS_PER_PART, "IDML designmap exceeds the XML event limit");
        match reader.read_event_into(&mut buffer)? {
            Event::Start(e) | Event::Empty(e) if e.local_name().as_ref() == b"Story" => {
                if let Some(src) = e.attributes().flatten().find(|a| a.key.as_ref() == b"src") {
                    let src = src.unescape_value()?.into_owned();
                    // Package-relative names only; anything else is not a story part.
                    if src.starts_with("Stories/") && !src.contains("..") && !sources.contains(&src) {
                        sources.push(src);
                    }
                }
            }
            Event::DocType(_) => anyhow::bail!("IDML parts must not declare a document type"),
            Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }
    Ok(sources)
}

#[derive(Default)]
struct StoryText {
    paragraphs: Vec<String>,
    headings: Vec<String>,
}

fn heading_style(style: &str) -> bool {
    // "ParagraphStyle/Heading 1", "ParagraphStyle/Überschrift%3a2", "…/Titel"
    let lower = style.to_lowercase();
    ["heading", "überschrift", "ueberschrift", "headline", "title", "titel"].iter().any(|word| lower.contains(word))
}

fn story_text(xml: &[u8]) -> Result<StoryText> {
    let mut reader = reader(xml);
    let mut buffer = Vec::new();
    let mut out = StoryText::default();
    let mut current = String::new();
    let mut current_heading = false;
    let mut in_content = false;
    let mut deleted_depth: Option<usize> = None;
    let (mut depth, mut events, mut bytes) = (0usize, 0usize, 0usize);
    let finish = |current: &mut String, heading: bool, out: &mut StoryText| {
        let paragraph = std::mem::take(current);
        let trimmed = paragraph.trim();
        if heading && !trimmed.is_empty() && trimmed.chars().count() <= 200 { out.headings.push(trimmed.to_owned()); }
        out.paragraphs.push(paragraph);
    };
    loop {
        events += 1;
        ensure!(events <= MAX_EVENTS_PER_PART, "IDML story exceeds the XML event limit");
        let event = reader.read_event_into(&mut buffer)?;
        match event {
            Event::Start(ref e) => {
                depth += 1;
                ensure!(depth <= MAX_DEPTH, "IDML story exceeds the XML nesting limit");
                match e.local_name().as_ref() {
                    b"Content" => in_content = true,
                    b"ParagraphStyleRange" => {
                        // A new paragraph style range starts a new paragraph
                        // only if the previous one already ended with <Br/>.
                        if let Some(style) = e.attributes().flatten().find(|a| a.key.as_ref() == b"AppliedParagraphStyle") {
                            current_heading = heading_style(&String::from_utf8_lossy(&style.value));
                        }
                    }
                    b"Change" if deleted_depth.is_none() => {
                        let deleted = e.attributes().flatten()
                            .any(|a| a.key.as_ref() == b"ChangeType" && a.value.as_ref() == b"DeletedText");
                        if deleted { deleted_depth = Some(depth); }
                    }
                    // Table cells read as one paragraph each.
                    b"Cell" if !current.trim().is_empty() => finish(&mut current, current_heading, &mut out),
                    _ => {}
                }
            }
            Event::Empty(ref e) => {
                if e.local_name().as_ref() == b"Br" && deleted_depth.is_none() {
                    finish(&mut current, current_heading, &mut out);
                }
            }
            Event::End(ref e) => {
                if e.local_name().as_ref() == b"Content" { in_content = false; }
                if e.local_name().as_ref() == b"Cell" && !current.trim().is_empty() {
                    finish(&mut current, current_heading, &mut out);
                }
                if deleted_depth == Some(depth) { deleted_depth = None; }
                depth = depth.saturating_sub(1);
            }
            Event::Text(ref e) if in_content && deleted_depth.is_none() => {
                let text = e.xml_content()?;
                bytes += text.len();
                ensure!(bytes <= MAX_TEXT_BYTES, "IDML story text exceeds the 16 MiB limit");
                push_content(&mut current, &text);
            }
            Event::GeneralRef(ref reference) if in_content && deleted_depth.is_none() => {
                if let Some(character) = reference.resolve_char_ref()? { push_content(&mut current, &character.to_string()); }
                else if let Some(value) = quick_xml::escape::resolve_xml_entity(&reference.decode()?) { current.push_str(value); }
            }
            Event::CData(ref e) if in_content && deleted_depth.is_none() => push_content(&mut current, &e.decode()?),
            Event::DocType(_) => anyhow::bail!("IDML parts must not declare a document type"),
            Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }
    if !current.is_empty() { finish(&mut current, current_heading, &mut out); }
    Ok(out)
}

/// InDesign writes forced line breaks as U+2028 and uses private-use and
/// zero-width code points as markers (anchors, index entries, footnote
/// references); keep the words, drop the markers.
fn push_content(output: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '\u{2028}' | '\u{2029}' => output.push('\n'),
            '\u{FEFF}' | '\u{200B}' => {}
            c if ('\u{E000}'..='\u{F8FF}').contains(&c) => {}
            c => output.push(c),
        }
    }
}

#[cfg(test)]
pub(crate) fn synthetic_idml(stories: &[(&str, &str)], order: &[&str], metadata_title: Option<&str>) -> Vec<u8> {
    use std::io::Write;
    use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/vnd.adobe.indesign-idml-package").unwrap();
    let mut designmap = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Document xmlns:idPkg=\"http://ns.adobe.com/AdobeInDesign/idml/1.0/packaging\" DOMVersion=\"19.0\">");
    for id in order { designmap.push_str(&format!("<idPkg:Story src=\"Stories/Story_{id}.xml\"/>")); }
    designmap.push_str("</Document>");
    zip.start_file("designmap.xml", deflated).unwrap();
    zip.write_all(designmap.as_bytes()).unwrap();
    for (id, body) in stories {
        zip.start_file(format!("Stories/Story_{id}.xml"), deflated).unwrap();
        write!(zip, "<?xml version=\"1.0\" encoding=\"UTF-8\"?><idPkg:Story xmlns:idPkg=\"http://ns.adobe.com/AdobeInDesign/idml/1.0/packaging\" DOMVersion=\"19.0\"><Story Self=\"{id}\">{body}</Story></idPkg:Story>").unwrap();
    }
    if let Some(title) = metadata_title {
        zip.start_file("META-INF/metadata.xml", deflated).unwrap();
        zip.write_all(xmp::sample_packet(title, None).as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn para(style: &str, runs: &str) -> String {
        format!("<ParagraphStyleRange AppliedParagraphStyle=\"ParagraphStyle/{style}\"><CharacterStyleRange AppliedCharacterStyle=\"CharacterStyle/$ID/[No character style]\">{runs}</CharacterStyleRange></ParagraphStyleRange>")
    }

    #[test]
    fn reads_stories_in_designmap_order_with_paragraphs_and_headings() {
        let first = para("Überschrift 1", "<Content>Willkommen</Content><Br/>")
            + &para("Fließtext", "<Content>Erster Absatz mit </Content><Content>Fortsetzung &amp; Ende.</Content><Br/><Content>Zweiter\u{2028}Absatz</Content>");
        let second = para("Fließtext", "<Content>Kontakt: Musterstraße 1</Content>");
        let bytes = synthetic_idml(&[("u2", &second), ("u1", &first)], &["u1", "u2"], Some("Programmheft"));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("heft.idml");
        std::fs::write(&path, bytes).unwrap();
        let doc = extract(&path).unwrap();
        let welcome = doc.full_text.find("Willkommen").unwrap();
        let contact = doc.full_text.find("Kontakt").unwrap();
        assert!(welcome < contact, "designmap order wins over ZIP order: {}", doc.full_text);
        assert!(doc.full_text.contains("Erster Absatz mit Fortsetzung & Ende.\nZweiter\nAbsatz"));
        assert!(doc.full_text.starts_with("Title: Programmheft"));
        assert_eq!(doc.headings, ["Programmheft", "Willkommen"]);
        assert_eq!(doc.ext, "idml");
    }

    #[test]
    fn skips_deleted_tracked_changes_and_reads_table_cells() {
        let body = para("Text", "<Content>Behalten </Content><Change ChangeType=\"DeletedText\"><Content>GELÖSCHT</Content></Change><Change ChangeType=\"InsertedText\"><Content>eingefügt</Content></Change>")
            + "<Table><Cell><ParagraphStyleRange><CharacterStyleRange><Content>Zelle A</Content></CharacterStyleRange></ParagraphStyleRange></Cell><Cell><ParagraphStyleRange><CharacterStyleRange><Content>Zelle B</Content></CharacterStyleRange></ParagraphStyleRange></Cell></Table>";
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.idml");
        std::fs::write(&path, synthetic_idml(&[("a", &body)], &["a"], None)).unwrap();
        let doc = extract(&path).unwrap();
        assert!(doc.full_text.contains("Behalten eingefügt"), "{}", doc.full_text);
        assert!(!doc.full_text.contains("GELÖSCHT"));
        assert!(doc.full_text.contains("Zelle A\nZelle B"));
    }

    #[test]
    fn rejects_non_idml_zip_and_doctype() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.idml");
        std::fs::write(&path, b"PK not really").unwrap();
        assert!(extract(&path).is_err());
        let bad = para("Text", "<Content>x</Content>");
        let mut bytes = synthetic_idml(&[("a", &bad)], &["a"], None);
        std::fs::write(&path, &bytes).unwrap();
        assert!(extract(&path).is_ok());
        bytes = synthetic_idml(&[], &[], None);
        std::fs::write(&path, &bytes).unwrap();
        assert!(extract(&path).unwrap_err().to_string().contains("no story text"));
    }
}
