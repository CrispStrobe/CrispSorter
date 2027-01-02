//! Native PDF text and source URL extraction. Use PDFium when available
//! and fall back to the Rust extractor.

use anyhow::{Context, Result};
use std::path::Path;

use super::ExtractedDocument;

pub fn extract(path: &Path) -> Result<ExtractedDocument> {
    extract_with_pages(path).map(|(document, _)| document)
}

/// Keep page boundaries until the OCR decision has been made. An adequate
/// digital first page must not hide later image-only pages in a mixed PDF.
pub fn extract_with_pages(path: &Path) -> Result<(ExtractedDocument, Vec<String>)> {
    let bytes = std::fs::read(path).with_context(|| format!("reading PDF {}", path.display()))?;
    extract_bytes_with_pages(&bytes)
}

pub(super) fn extract_bytes_with_pages(bytes: &[u8]) -> Result<(ExtractedDocument, Vec<String>)> {
    #[cfg(feature = "pdf-render")]
    let pdfium_pages = extract_pdfium_pages(bytes).ok();
    #[cfg(not(feature = "pdf-render"))]
    let pdfium_pages = None;

    // Use the metadata parse for the Rust fallback too.
    let rust_doc = lopdf::Document::load_mem(bytes);
    let source_url = rust_doc.as_ref().ok().and_then(source_url_from_document);
    let pages = extract_pages(pdfium_pages, rust_doc)?;
    let text = pages.join(super::page_source::PAGE_SEPARATOR);
    Ok((ExtractedDocument {
        full_text: text,
        // Native PDF text extraction does not surface heading structure.
        headings: Vec::new(),
        // Filled in by the dispatcher.
        ext: String::new(),
        // Filled in by the dispatcher's post-LID hook when an
        // `ExtractOptions.text_lid_model` was supplied.
        language: None,
        // Filled in by the dispatcher's post-translate hook when
        // an `ExtractOptions.translate_to` was supplied.
        translated_text: None,
        translated_to_lang: None,
        audio: None,
        image_exif: None,
        source_url,
        // v107 — PDF tag lift not implemented yet (would require XMP
        // dc:subject parse).  Empty Vec keeps the wire happy.
        tags: vec![],
        audio_pcm: None,
        ..Default::default()
    }, pages))
}

fn extract_pages(
    pdfium_pages: Option<Vec<String>>,
    rust_doc: lopdf::Result<lopdf::Document>,
) -> Result<Vec<String>> {
    if let Some(pages) = pdfium_pages {
        if pages.iter().all(|page| page_needs_ocr(page, 1)) {
            // Keep PDFium's blank page slots for OCR unless Rust recovers text
            // with the same page boundaries.
            if let Ok(recovered) = extract_rust_pages(rust_doc) {
                if recovered.len() == pages.len()
                    && recovered.iter().any(|page| !page_needs_ocr(page, 1))
                {
                    return Ok(recovered);
                }
            }
        }
        return Ok(pages);
    }
    extract_rust_pages(rust_doc)
}

#[cfg(feature = "pdf-render")]
fn extract_pdfium_pages(bytes: &[u8]) -> Result<Vec<String>> {
    let pdfium = super::page_source::pdfium()?;
    let doc = pdfium.load_pdf_from_byte_slice(bytes, None)?;
    let pages = doc.pages();
    anyhow::ensure!(!pages.is_empty(), "PDFium found no PDF pages");
    (0..pages.len())
        .map(|index| Ok(pages.get(index)?.text()?.all().replace("\r\n", "\n")))
        .collect()
}

fn extract_rust_pages(rust_doc: lopdf::Result<lopdf::Document>) -> Result<Vec<String>> {
    let mut doc = rust_doc.context("loading PDF in the Rust extractor")?;
    if doc.is_encrypted() {
        doc.decrypt("")?;
    }
    // pdf-extract can panic on malformed streams and fonts. Isolate the
    // failure so the remaining inputs and PDFium page slots can still be used.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut pages = Vec::new();
        loop {
            let mut text = String::new();
            let mut output = pdf_extract::PlainTextOutput::new(&mut text);
            if pdf_extract::output_doc_page(&doc, &mut output, pages.len() as u32 + 1).is_err() {
                break;
            }
            pages.push(text);
        }
        pages
    }))
    .map_err(|_| anyhow::anyhow!("Rust PDF text extraction failed on malformed content"))
}

pub fn page_needs_ocr(text: &str, min_chars: usize) -> bool {
    min_chars == usize::MAX || text.chars().filter(|c| !c.is_whitespace() && !c.is_control()).count() < min_chars
}

/// Preserve good native pages exactly and request OCR only for deficient ones.
/// Failure is attached to its page number instead of returning partial success.
pub(crate) fn merge_ocr_pages(
    pages: &[String],
    min_chars: usize,
    recognize: impl FnMut(usize) -> Result<String>,
) -> Result<Vec<String>> {
    let needs: Vec<bool> = pages.iter().map(|text| page_needs_ocr(text, min_chars)).collect();
    merge_planned_ocr_pages(pages, &needs, recognize)
}

/// [`merge_ocr_pages`] with an explicit per-page decision (see [`ocr_page_plan`]).
pub(crate) fn merge_planned_ocr_pages(
    pages: &[String],
    needs_ocr: &[bool],
    mut recognize: impl FnMut(usize) -> Result<String>,
) -> Result<Vec<String>> {
    use anyhow::Context;
    pages.iter().enumerate().map(|(index, text)| {
        if needs_ocr.get(index).copied().unwrap_or(false) {
            recognize(index).with_context(|| format!("OCR failed on PDF page {}/{}", index + 1, pages.len()))
        } else { Ok(text.clone()) }
    }).collect()
}

/// Per-page OCR decision for a PDF whose native text is already extracted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OcrPagePlan {
    pub needs_ocr: Vec<bool>,
    /// `inspector` when pdf-inspector classified every page, else `threshold`.
    pub basis: &'static str,
    /// pdf-inspector's reason codes per page (empty under `threshold`).
    pub reasons: Vec<Vec<String>>,
}

/// Reasons that mean the page's text layer cannot be trusted or is absent.
const OCR_REASONS: &[&str] = &["scanned", "no_text", "vector_text", "suspected_garbled_text", "unspecified"];

/// Decide which pages to OCR. pdf-inspector inspects each page's content
/// stream (image-only pages, text drawn as outlines, broken font encodings)
/// instead of counting extracted characters, so a short but genuine text
/// page is not re-recognised and a page whose text decodes to garbage is.
/// An invisible text layer over a scan (an earlier OCR pass) is re-read only
/// when the character threshold also says its text is deficient. Without
/// pdf-inspector, or when it cannot read the file or disagrees about the
/// page count, the character threshold decides as before.
pub(crate) fn ocr_page_plan(bytes: Option<&[u8]>, pages: &[String], min_chars: usize) -> OcrPagePlan {
    let threshold = || OcrPagePlan {
        needs_ocr: pages.iter().map(|text| page_needs_ocr(text, min_chars)).collect(),
        basis: "threshold",
        reasons: vec![Vec::new(); pages.len()],
    };
    if min_chars == usize::MAX {
        return threshold();
    }
    let Some(reasons) = bytes.and_then(|bytes| inspector_reasons(bytes, pages.len())) else { return threshold() };
    let needs_ocr = pages.iter().zip(&reasons).map(|(text, reasons)| {
        if reasons.iter().any(|reason| OCR_REASONS.contains(&reason.as_str())) {
            true
        } else if !reasons.is_empty() {
            page_needs_ocr(text, min_chars)
        } else {
            // A page pdf-inspector reads as text but that produced nothing
            // natively still deserves a recognition pass.
            page_needs_ocr(text, 1)
        }
    }).collect();
    OcrPagePlan { needs_ocr, basis: "inspector", reasons }
}

/// PDFs larger than this keep the threshold policy rather than parse twice.
#[cfg(feature = "anydoc")]
const MAX_INSPECTOR_BYTES: usize = 512 * 1024 * 1024;

#[cfg(feature = "anydoc")]
fn inspector_reasons(bytes: &[u8], page_count: usize) -> Option<Vec<Vec<String>>> {
    if bytes.len() > MAX_INSPECTOR_BYTES || page_count == 0 {
        return None;
    }
    // Every page, and no whole-document "text-based" shortcut: pdf-inspector
    // lists no per-page OCR candidates for a document it classifies as
    // text-based, which would hide the scanned pages of a mostly digital PDF.
    // Above 1.0 the ratio never matches, so any document with images goes
    // through the per-page analysis (one without images stays text-based).
    let config = pdf_inspector::DetectionConfig {
        strategy: pdf_inspector::ScanStrategy::Full,
        text_page_ratio_threshold: 1.01,
        ..Default::default()
    };
    let result = std::panic::catch_unwind(|| pdf_inspector::detect_pdf_type_mem_with_config(bytes, config))
        .ok()?
        .ok()?;
    if result.page_count as usize != page_count {
        return None;
    }
    let mut reasons = vec![Vec::new(); page_count];
    for page in &result.pages_needing_ocr {
        if let Some(slot) = (*page as usize).checked_sub(1).and_then(|index| reasons.get_mut(index)) {
            if slot.is_empty() { slot.push("unspecified".to_owned()); }
        }
    }
    for (page, page_reasons) in result.ocr_reasons_by_page {
        if let Some(slot) = (page as usize).checked_sub(1).and_then(|index| reasons.get_mut(index)) {
            *slot = page_reasons;
        }
    }
    Some(reasons)
}

#[cfg(not(feature = "anydoc"))]
fn inspector_reasons(_bytes: &[u8], _page_count: usize) -> Option<Vec<Vec<String>>> {
    None
}

/// Best-effort lift of a source URL from a PDF's metadata.  Tries
/// (in order):
///
/// 1. `Info` dict, key `/URL` — rare but unambiguous when present.
/// 2. XMP packet, `<dc:source>` — the academic-paper convention
///    (Springer / Elsevier / arXiv tooling write this).
/// 3. XMP packet, `<xmp:URL>` — older Adobe-era convention.
///
/// Soft-fails: any lopdf error / missing key / non-URL string just
/// returns None.  We don't try to validate the URL shape — the
/// caller treats it as opaque provenance.
pub(crate) fn extract_source_url(path: &Path) -> Option<String> {
    let doc = lopdf::Document::load(path).ok()?;
    source_url_from_document(&doc)
}

fn source_url_from_document(doc: &lopdf::Document) -> Option<String> {
    // 1. Info dict /URL
    if let Some(url) = read_info_url(doc) {
        return Some(url);
    }
    // 2/3. XMP packet
    if let Some(url) = read_xmp_url(doc) {
        return Some(url);
    }
    None
}

fn read_info_url(doc: &lopdf::Document) -> Option<String> {
    use lopdf::Object;
    let info_id = match doc.trailer.get(b"Info") {
        Ok(Object::Reference(r)) => *r,
        _ => return None,
    };
    let dict = match doc.get_object(info_id) {
        Ok(Object::Dictionary(d)) => d,
        _ => return None,
    };
    // PDF metadata strings are often Latin-1 or UTF-16 BE; lopdf's
    // helper returns &[u8] which we decode lossily.
    let val = dict.get(b"URL").ok()?;
    let bytes = match val {
        Object::String(b, _) => b.as_slice(),
        _ => return None,
    };
    let s = decode_pdf_string(bytes);
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.to_string())
}

fn read_xmp_url(doc: &lopdf::Document) -> Option<String> {
    use lopdf::Object;
    // Find the /Metadata stream on the catalog.
    let catalog_id = doc.trailer.get(b"Root").ok()?;
    let catalog_id = match catalog_id {
        Object::Reference(r) => *r,
        _ => return None,
    };
    let catalog = match doc.get_object(catalog_id).ok()? {
        Object::Dictionary(d) => d,
        _ => return None,
    };
    let meta_id = catalog.get(b"Metadata").ok()?;
    let meta_id = match meta_id {
        Object::Reference(r) => *r,
        _ => return None,
    };
    let stream = match doc.get_object(meta_id).ok()? {
        Object::Stream(s) => s,
        _ => return None,
    };
    let xml_bytes = stream
        .get_plain_content()
        .or_else(|_| stream.decompressed_content())
        .ok()?;
    let xml = String::from_utf8_lossy(&xml_bytes);
    // Tag-soup extract — no full XML parse for so little gain.
    for tag in &["dc:source", "xmp:URL"] {
        let open = format!("<{tag}>");
        let close = format!("</{tag}>");
        if let Some(start) = xml.find(&open) {
            let after = &xml[start + open.len()..];
            if let Some(end) = after.find(&close) {
                let val = after[..end].trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

fn decode_pdf_string(bytes: &[u8]) -> String {
    // BOM-marked UTF-16 BE (the standard PDF / Adobe metadata
    // encoding) — quick decode without a unicode-bom crate.
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&u16s);
    }
    // Otherwise treat as Latin-1 (PDF default).
    bytes.iter().map(|&b| b as char).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_pdf_ocr_keeps_native_pages_and_original_page_positions() {
        let source = vec!["A complete digital opening page, already searchable.".into(), "".into(),
            "Native final page with punctuation and umlauts: Grüße.".into()];
        let mut calls = Vec::new();
        let output = merge_ocr_pages(&source, 20, |page| {
            calls.push(page);
            Ok("Recognized scan on page two.".into())
        }).unwrap();
        assert_eq!(calls, vec![1]);
        assert_eq!(output[0], source[0]);
        assert_eq!(output[1], "Recognized scan on page two.");
        assert_eq!(output[2], source[2]);
    }

    /// Three pages: short genuine text, an image-only scan, long text.
    fn short_scan_long_pdf() -> Vec<u8> {
        use lopdf::{dictionary, Document, Object, Stream};
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font = doc.add_object(dictionary! {"Type"=>"Font", "Subtype"=>"Type1", "BaseFont"=>"Helvetica"});
        let image = doc.add_object(Stream::new(dictionary! {"Type"=>"XObject", "Subtype"=>"Image", "Width"=>600, "Height"=>800,
            "ColorSpace"=>"DeviceGray", "BitsPerComponent"=>8}, vec![200u8; 600 * 800]));
        let text_resources = doc.add_object(dictionary! {"Font"=>dictionary! {"F1"=>font}});
        let image_resources = doc.add_object(dictionary! {"XObject"=>dictionary! {"Im1"=>image}});
        let long = "A long digital page with plenty of searchable characters well above any threshold.";
        let contents = [
            "BT /F1 12 Tf 72 700 Td (Kurz) Tj 0 -14 Td (Notiz) Tj 0 -14 Td (Ende) Tj ET".to_owned(),
            "q 612 0 0 792 0 0 cm /Im1 Do Q".to_owned(),
            format!("BT /F1 12 Tf 72 700 Td ({long}) Tj 0 -14 Td ({long}) Tj 0 -14 Td ({long}) Tj ET"),
        ];
        let mut pages = Vec::new();
        for (index, content) in contents.into_iter().enumerate() {
            let resources = if index == 1 { image_resources } else { text_resources };
            let content = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
            let page = doc.add_object(dictionary! {"Type"=>"Page", "Parent"=>pages_id,
                "MediaBox"=>vec![0.into(),0.into(),612.into(),792.into()], "Resources"=>resources, "Contents"=>content});
            pages.push(Object::Reference(page));
        }
        doc.objects.insert(pages_id, Object::Dictionary(dictionary! {"Type"=>"Pages", "Count"=>3, "Kids"=>pages}));
        let catalog = doc.add_object(dictionary! {"Type"=>"Catalog", "Pages"=>pages_id});
        doc.trailer.set("Root", catalog);
        let mut bytes = Vec::new();
        doc.save_to(&mut bytes).unwrap();
        bytes
    }

    #[test]
    fn ocr_plan_falls_back_to_the_threshold_without_inspection() {
        let pages = vec!["Kurz Notiz Ende".to_owned(), String::new(), "x".repeat(80)];
        let plan = ocr_page_plan(None, &pages, 50);
        assert_eq!((plan.basis, plan.needs_ocr.as_slice()), ("threshold", &[true, true, false][..]));
        let garbage = ocr_page_plan(Some(b"not a pdf"), &pages, 50);
        assert_eq!(garbage.basis, "threshold");
        // Forced OCR is never second-guessed.
        assert_eq!(ocr_page_plan(Some(&short_scan_long_pdf()), &pages, usize::MAX).needs_ocr, vec![true; 3]);
        let mut calls = Vec::new();
        merge_planned_ocr_pages(&pages, &[false, true, false], |index| { calls.push(index); Ok("scan".into()) }).unwrap();
        assert_eq!(calls, vec![1]);
    }

    #[cfg(feature = "anydoc")]
    #[test]
    fn ocr_plan_uses_page_classification_instead_of_character_counts() {
        let bytes = short_scan_long_pdf();
        let pages = vec!["Kurz Notiz Ende".to_owned(), String::new(), "x".repeat(200)];
        let plan = ocr_page_plan(Some(&bytes), &pages, 50);
        assert_eq!(plan.basis, "inspector", "{plan:?}");
        assert_eq!(plan.needs_ocr, vec![false, true, false], "{plan:?}");
        assert!(!plan.reasons[1].is_empty());
        // A page count mismatch keeps the old policy.
        assert_eq!(ocr_page_plan(Some(&bytes), &pages[..2], 50).basis, "threshold");
    }

    #[test]
    fn native_pdf_page_extraction_retains_a_blank_scanned_page_slot() {
        use lopdf::{dictionary, Document, Object, Stream};
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font = doc.add_object(dictionary! {"Type"=>"Font", "Subtype"=>"Type1", "BaseFont"=>"Helvetica"});
        let resources = doc.add_object(dictionary! {"Font"=>dictionary! {"F1"=>font}});
        let mut pages = Vec::new();
        for text in ["Digital opening page contains enough text to pass the OCR threshold.", ""] {
            let bytes = if text.is_empty() { Vec::new() } else {
                format!("BT /F1 12 Tf 72 700 Td ({text}) Tj ET").into_bytes()
            };
            let content = doc.add_object(Stream::new(dictionary!{}, bytes));
            let page = doc.add_object(dictionary! {"Type"=>"Page", "Parent"=>pages_id,
                "MediaBox"=>vec![0.into(),0.into(),612.into(),792.into()], "Resources"=>resources, "Contents"=>content});
            pages.push(Object::Reference(page));
        }
        doc.objects.insert(pages_id, Object::Dictionary(dictionary! {"Type"=>"Pages", "Count"=>2, "Kids"=>pages}));
        let catalog = doc.add_object(dictionary! {"Type"=>"Catalog", "Pages"=>pages_id});
        doc.trailer.set("Root", catalog);
        let url = "https://example.org/mixed";
        let info = doc.add_object(dictionary! {"URL"=>Object::string_literal(url)});
        doc.trailer.set("Info", info);
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("mixed.pdf");
        doc.save(&path).unwrap();
        let (document, pages) = extract_with_pages(&path).unwrap();
        assert_eq!(document.source_url.as_deref(), Some(url));
        assert_eq!(pages.len(), 2);
        assert!(pages[0].contains("Digital opening"));
        assert!(page_needs_ocr(&pages[1], 20));
        let rust_pages = extract_pages(None, Document::load(&path)).unwrap();
        assert_eq!(rust_pages, pdf_extract::extract_text_by_pages(&path).unwrap());
        let recovered = extract_pages(Some(vec![String::new(); 2]), Document::load(&path)).unwrap();
        assert_eq!(recovered, rust_pages);
        let mut calls = Vec::new();
        let merged = merge_ocr_pages(&pages, 20, |index| { calls.push(index); Ok("Scanned second page".into()) }).unwrap();
        assert_eq!(calls, vec![1]);
        assert_eq!(merged[0], pages[0]);
        assert_eq!(merged[1], "Scanned second page");
    }

    #[test]
    fn force_ocr_and_page_failure_never_return_partial_native_success() {
        let source = vec!["Native one".into(), "Native two".into()];
        let mut calls = Vec::new();
        let output = merge_ocr_pages(&source, usize::MAX, |page| {
            calls.push(page); Ok(format!("OCR {page}"))
        }).unwrap();
        assert_eq!(calls, vec![0, 1]);
        assert_eq!(output, vec!["OCR 0", "OCR 1"]);
        let error = merge_ocr_pages(&source, usize::MAX, |page| {
            if page == 1 { anyhow::bail!("selected model is missing"); }
            Ok("First page".into())
        }).unwrap_err();
        assert!(format!("{error:#}").contains("page 2/2"));
        assert!(format!("{error:#}").contains("selected model is missing"));
        assert!(page_needs_ocr("\n \t \n", 1));
        assert!(!page_needs_ocr("", 0));
    }

    #[test]
    fn xmp_url_extraction_via_tag_soup() {
        // Synthesise an XMP fragment to exercise the tag-soup path
        // in isolation from lopdf's stream reading.
        let xml = r#"
            <?xpacket begin='?'?>
            <rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/">
                <dc:source>https://arxiv.org/abs/2401.12345</dc:source>
            </rdf:Description>
            <?xpacket end='r'?>
        "#;
        // Inline reproduction of the find() loop for unit-test scope.
        let mut found = None;
        for tag in &["dc:source", "xmp:URL"] {
            let open = format!("<{tag}>");
            let close = format!("</{tag}>");
            if let Some(s) = xml.find(&open) {
                let rest = &xml[s + open.len()..];
                if let Some(e) = rest.find(&close) {
                    found = Some(rest[..e].trim().to_string());
                    break;
                }
            }
        }
        assert_eq!(found.as_deref(), Some("https://arxiv.org/abs/2401.12345"));
    }

    #[test]
    fn decode_pdf_string_handles_utf16_be_bom() {
        // PDF metadata strings: BOM-marked UTF-16 BE is the spec.
        let mut bytes = vec![0xFE, 0xFF];
        for c in "https://example.org/x".encode_utf16() {
            bytes.extend_from_slice(&c.to_be_bytes());
        }
        let decoded = decode_pdf_string(&bytes);
        assert_eq!(decoded, "https://example.org/x");
    }

    #[test]
    fn decode_pdf_string_falls_back_to_latin1() {
        // No BOM → Latin-1 default.
        let bytes = b"plain ascii";
        assert_eq!(decode_pdf_string(bytes), "plain ascii");
    }
}
