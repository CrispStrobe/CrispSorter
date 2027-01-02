//! Adobe InDesign binary documents (`.indd`, `.indt`): metadata only.
//!
//! The story text of a binary InDesign database is not recoverable without
//! InDesign itself, so this reader does not pretend to extract it. It scans
//! the file, in bounded chunks, for XMP packets: the document's own packet
//! (title, description, creators, keywords, dates, creator tool) plus the
//! packets InDesign keeps for placed assets. The document packet usually
//! carries a JPEG page thumbnail (`xmpGImg:image`); when the caller enables
//! OCR, that thumbnail goes through the regular image OCR path.

use anyhow::{ensure, Context, Result};
use std::{io::Read, path::Path, time::{Duration, Instant}};

use super::{xmp, ExtractedDocument};

/// The InDesign database GUID that opens every `.indd`/`.indt` file.
pub const INDD_MAGIC: [u8; 16] = [
    0x06, 0x06, 0xED, 0xF5, 0xD8, 0x1D, 0x46, 0xE5, 0xBD, 0x31, 0xEF, 0xE7, 0xFE, 0x74, 0xB7, 0x1D,
];
pub const INDD_EXTS: &[&str] = &["indd", "indt"];

const MAX_SCAN_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const SCAN_TIME: Duration = Duration::from_secs(30);
const CHUNK_BYTES: usize = 32 * 1024 * 1024;
const MAX_PACKETS: usize = 256;
const MAX_ASSET_TEXT_BYTES: usize = 64 * 1024;

/// OCR for an embedded preview image: bytes plus the image extension.
pub type PreviewOcr<'a> = &'a dyn Fn(&[u8], &'static str) -> Result<String>;

pub fn extract(path: &Path, ocr: Option<PreviewOcr<'_>>) -> Result<ExtractedDocument> {
    let mut file = std::fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mut magic = [0u8; 16];
    file.read_exact(&mut magic).context("InDesign file is shorter than its header")?;
    ensure!(magic == INDD_MAGIC, "Not an InDesign document (database header GUID missing)");
    let packets = scan_packets(file, MAX_SCAN_BYTES, SCAN_TIME)?;
    from_packets(&packets, ocr)
}

/// Read the file in chunks that overlap by one maximum packet length, so a
/// packet straddling a chunk boundary is still found exactly once.
fn scan_packets(mut input: impl Read, max_bytes: u64, time: Duration) -> Result<Vec<Vec<u8>>> {
    let deadline = Instant::now() + time;
    let overlap = xmp::MAX_PACKET_BYTES;
    let mut window: Vec<u8> = Vec::with_capacity(CHUNK_BYTES + overlap);
    let mut scanned = 16u64;
    let mut packets = Vec::new();
    let mut seen_ends = 0usize; // window offset before which packets were taken
    loop {
        ensure!(Instant::now() < deadline, "InDesign metadata scan exceeded its time limit");
        let before = window.len();
        window.resize(before + CHUNK_BYTES, 0);
        let mut read = 0;
        while read < CHUNK_BYTES {
            let count = input.read(&mut window[before + read..])?;
            if count == 0 { break; }
            read += count;
        }
        window.truncate(before + read);
        scanned += read as u64;
        let at_end = read == 0 || scanned >= max_bytes;
        let base = seen_ends;
        for range in xmp::find_packets(&window[base..], MAX_PACKETS - packets.len()) {
            let (start, end) = (base + range.start, base + range.end);
            packets.push(window[start..end].to_vec());
            seen_ends = end;
        }
        if at_end || packets.len() >= MAX_PACKETS { break; }
        // Keep only the tail that could hold the start of an unfinished packet.
        let keep_from = window.len().saturating_sub(overlap).max(seen_ends);
        window.drain(..keep_from);
        seen_ends = seen_ends.saturating_sub(keep_from);
    }
    Ok(packets)
}

fn from_packets(packets: &[Vec<u8>], ocr: Option<PreviewOcr<'_>>) -> Result<ExtractedDocument> {
    let parsed: Vec<xmp::XmpInfo> = packets.iter().filter_map(|packet| xmp::parse(packet).ok()).collect();
    ensure!(!parsed.is_empty(), "InDesign document carries no readable XMP metadata; indexed as file metadata only");
    // The document's own packet names InDesign as its creator tool; the rest
    // describe placed images and linked files.
    let primary = parsed.iter().position(|info| info.creator_tool.as_deref().is_some_and(|tool| tool.contains("InDesign")))
        .unwrap_or(0);
    let document = &parsed[primary];
    let mut doc = ExtractedDocument { ext: "indd".into(), ..Default::default() };
    doc.full_text.push_str("InDesign document (metadata only; story text is not readable from the binary format)\n");
    let own = document.to_text();
    if !own.is_empty() { doc.full_text.push_str(&own); doc.full_text.push('\n'); }
    if let Some(title) = document.title.clone().or_else(|| document.headline.clone()) { doc.headings.push(title); }

    let mut assets = String::new();
    for (index, info) in parsed.iter().enumerate() {
        if index == primary || info.is_empty() { continue; }
        let line = [info.title.as_deref(), info.headline.as_deref(), info.description.as_deref()]
            .into_iter().flatten().chain(info.creators.iter().map(String::as_str)).collect::<Vec<_>>().join(" — ");
        if line.is_empty() || assets.contains(&line) || assets.len() + line.len() > MAX_ASSET_TEXT_BYTES { continue; }
        assets.push_str(&line);
        assets.push('\n');
    }
    if !assets.is_empty() {
        doc.full_text.push_str("\nPlaced asset metadata:\n");
        doc.full_text.push_str(&assets);
    }

    doc.tags.push("extraction:metadata-only".into());
    if let (Some(ocr), Some((bytes, ext))) = (ocr, document.thumbnail_image()) {
        match ocr(&bytes, ext) {
            Ok(text) if !text.trim().is_empty() => {
                doc.full_text.push_str("\nPreview OCR:\n");
                doc.full_text.push_str(text.trim());
                doc.full_text.push('\n');
                doc.tags.push("extraction:preview-ocr".into());
            }
            Ok(_) => {}
            Err(error) => {
                eprintln!("[indd] thumbnail OCR failed: {error:#}");
                doc.tags.push("extraction:preview-ocr-failed".into());
            }
        }
    }
    Ok(doc)
}

#[cfg(test)]
pub(crate) fn synthetic_indd(title: &str, thumbnail: Option<&[u8]>) -> Vec<u8> {
    use base64::Engine;
    let encoded = thumbnail.map(|bytes| base64::engine::general_purpose::STANDARD.encode(bytes));
    let mut bytes = INDD_MAGIC.to_vec();
    bytes.extend(std::iter::repeat_n(0xA5u8, 4096));
    bytes.extend(xmp::sample_packet("Placed photo caption", None).replace("Adobe InDesign 19.0 (Windows)", "Adobe Photoshop").as_bytes());
    bytes.extend(std::iter::repeat_n(0u8, 1024));
    bytes.extend(xmp::sample_packet(title, encoded.as_deref()).as_bytes());
    bytes.extend(std::iter::repeat_n(0x5Au8, 2048));
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_jpeg() -> Vec<u8> {
        let image = image::RgbImage::from_pixel(8, 8, image::Rgb([200, 30, 30]));
        let mut out = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(image).write_to(&mut out, image::ImageFormat::Jpeg).unwrap();
        out.into_inner()
    }

    #[test]
    fn extracts_document_metadata_and_names_it_metadata_only() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("brochure.indd");
        std::fs::write(&path, synthetic_indd("Herbstprogramm", None)).unwrap();
        let doc = extract(&path, None).unwrap();
        assert!(doc.full_text.contains("Title: Herbstprogramm"), "{}", doc.full_text);
        assert!(doc.full_text.contains("Creator: Erika Muster; Max Beispiel"));
        assert!(doc.full_text.contains("Placed asset metadata:\nPlaced photo caption"));
        assert_eq!(doc.headings, ["Herbstprogramm"]);
        assert!(doc.tags.contains(&"extraction:metadata-only".into()));
    }

    #[test]
    fn thumbnail_reaches_the_ocr_callback_only_when_given() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("flyer.indd");
        let jpeg = tiny_jpeg();
        std::fs::write(&path, synthetic_indd("Flyer", Some(&jpeg))).unwrap();
        let seen = std::cell::RefCell::new(None);
        let ocr = |bytes: &[u8], ext: &'static str| { *seen.borrow_mut() = Some((bytes.to_vec(), ext)); Ok("PREVIEW WORDS".to_string()) };
        let doc = extract(&path, Some(&ocr)).unwrap();
        assert_eq!(seen.borrow().as_ref().map(|(b, e)| (b.as_slice(), *e)), Some((jpeg.as_slice(), "jpg")));
        assert!(doc.full_text.contains("Preview OCR:\nPREVIEW WORDS"));
        assert!(doc.tags.contains(&"extraction:preview-ocr".into()));
    }

    #[test]
    fn rejects_foreign_files_and_files_without_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fake.indd");
        std::fs::write(&path, b"not an indesign database at all").unwrap();
        assert!(extract(&path, None).unwrap_err().to_string().contains("Not an InDesign"));
        let mut bare = INDD_MAGIC.to_vec(); bare.extend([0u8; 100]);
        std::fs::write(&path, bare).unwrap();
        assert!(extract(&path, None).unwrap_err().to_string().contains("metadata only"));
    }

    #[test]
    fn packets_across_chunk_boundaries_are_found_once() {
        let packet = xmp::sample_packet("Boundary", None);
        let mut data = vec![0u8; CHUNK_BYTES - 20];
        data.extend(packet.as_bytes());
        data.extend(vec![0u8; 100]);
        data.extend(packet.as_bytes());
        let found = scan_packets(std::io::Cursor::new(data), u64::MAX, Duration::from_secs(30)).unwrap();
        assert_eq!(found.len(), 2);
    }
}
