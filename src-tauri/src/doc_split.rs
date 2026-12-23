//! Find where each document starts in one ordered stack of pages.
//!
//! The boundary model is CrispEmbed's native PageCleave port. It reads the page
//! text and, when available, a small grey picture of each page. The result is a
//! suggestion the user reviews: nothing is split or moved here.
//!
//! Needs the additive `crispembed_doc_split_*` ABI, so it sits behind the
//! `doc-split` feature and reports itself unavailable in other builds.

use serde::Serialize;
use serde_json::{json, Value};

/// Registry name, and the `extras` name the model manager plans it under.
pub const MODEL: &str = "pagecleave";
pub const EXTRA: &str = "documents";
/// The picture features were trained on 150 dpi renders.
#[cfg(any(test, all(feature = "doc-split", feature = "pdf-render")))]
const RENDER_DPI: f32 = 150.0;
pub const UNAVAILABLE: &str =
    "Finding documents requires a build with document splitting enabled (the `doc-split` feature and a matching CrispEmbed library).";

pub const fn available() -> bool { cfg!(feature = "doc-split") }

/// One document. Page numbers start at 1 and both ends are included.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FoundDocument {
    pub first_page: usize,
    pub last_page: usize,
    /// Model score that this page starts a document. Always 1 for page 1.
    pub start_probability: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct FoundDocuments {
    pub page_count: usize,
    pub documents: Vec<FoundDocument>,
    /// Pages without any text: their boundaries rest on the picture alone.
    pub pages_without_text: usize,
}

impl FoundDocuments {
    /// `1-3,4,5-9`: the range syntax of the PDF split tool and CLI.
    pub fn ranges(&self) -> String {
        self.documents.iter().map(|d| {
            if d.first_page == d.last_page { d.first_page.to_string() } else { format!("{}-{}", d.first_page, d.last_page) }
        }).collect::<Vec<_>>().join(",")
    }

    /// 0-based start and exclusive end, as `pdf_ops::split_pdf` takes them.
    pub fn zero_based(&self) -> Vec<(usize, usize)> {
        self.documents.iter().map(|d| (d.first_page - 1, d.last_page)).collect()
    }
}

pub fn check_cut(cut: Option<f64>) -> Result<(), String> {
    match cut {
        Some(c) if !(0.0..=1.0).contains(&c) => Err("The document threshold must be between 0 and 1.".into()),
        _ => Ok(()),
    }
}

/// Fail with the model-download request the UI and CLI already understand.
#[cfg(feature = "doc-split")]
fn require_model() -> Result<String, String> {
    crate::ocr_models::gate(&crate::ocr_models::plan_extras(&[EXTRA.to_owned()]).models)?;
    crate::model_provisioning::resolve_model(MODEL, Some(false))
}

/// `squares` holds one prepared page picture per text, back to back.
#[cfg(feature = "doc-split")]
fn split_with(model: &str, texts: &[String], squares: &[u8], cut: Option<f64>) -> Result<FoundDocuments, String> {
    let mut splitter = crispembed::DocSplitter::new_with_download(model, Some(false))?;
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let documents = splitter.split(&refs, Some(squares), cut)?.into_iter().map(|d| FoundDocument {
        first_page: d.first_page.max(1) as usize,
        last_page: d.last_page.max(1) as usize,
        start_probability: d.start_probability,
    }).collect();
    Ok(FoundDocuments {
        page_count: texts.len(),
        documents,
        pages_without_text: texts.iter().filter(|t| t.trim().is_empty()).count(),
    })
}

/// Prepare one page at a time, so only 224 x 224 bytes per page are kept.
#[cfg(feature = "doc-split")]
fn square(image: &image::RgbImage) -> Result<Vec<u8>, String> {
    crispembed::DocSplitter::prepare(image.as_raw(), image.width() as usize, image.height() as usize, 3)
}

/// `load(i)` returns page `i` upright and opaque.
#[cfg(feature = "doc-split")]
pub fn find_in_pages(
    texts: &[String],
    cut: Option<f64>,
    mut load: impl FnMut(usize) -> Result<image::RgbImage, String>,
) -> Result<FoundDocuments, String> {
    check_cut(cut)?;
    if texts.is_empty() { return Err("There are no pages to examine.".into()); }
    let model = require_model()?;
    let mut squares = Vec::with_capacity(texts.len() * crispembed::doc_split::SQUARE_BYTES);
    for index in 0..texts.len() {
        let page = load(index).and_then(|image| square(&image)).map_err(|e| format!("Page {}: {e}", index + 1))?;
        squares.extend(page);
    }
    split_with(&model, texts, &squares, cut)
}

#[cfg(not(feature = "doc-split"))]
pub fn find_in_pages(
    _texts: &[String],
    _cut: Option<f64>,
    _load: impl FnMut(usize) -> Result<image::RgbImage, String>,
) -> Result<FoundDocuments, String> { Err(UNAVAILABLE.into()) }

/// Use the PDF's own text layer plus renders of its pages.
#[cfg(all(feature = "doc-split", feature = "pdf-render"))]
pub fn find_in_pdf(path: &std::path::Path, cut: Option<f64>) -> Result<FoundDocuments, String> {
    check_cut(cut)?;
    let model = require_model()?;
    let (_, texts) = crate::extractors::pdf::extract_with_pages(path).map_err(|e| format!("Read PDF text: {e:#}"))?;
    let mut squares = Vec::with_capacity(texts.len() * crispembed::doc_split::SQUARE_BYTES);
    let mut rendered = 0usize;
    crate::extractors::page_source::visit_pdf_rgb(path, RENDER_DPI, |image| {
        squares.extend(square(&image).map_err(anyhow::Error::msg)?);
        rendered += 1;
        Ok(())
    }).map_err(|e| format!("Render PDF pages: {e:#}"))?;
    if rendered != texts.len() {
        return Err(format!("The PDF has {rendered} pages but text for {}.", texts.len()));
    }
    split_with(&model, &texts, &squares, cut)
}

#[cfg(not(all(feature = "doc-split", feature = "pdf-render")))]
pub fn find_in_pdf(_path: &std::path::Path, _cut: Option<f64>) -> Result<FoundDocuments, String> {
    Err(if available() { "Finding documents in a PDF requires a build with PDF rendering enabled.".into() } else { UNAVAILABLE.into() })
}

/// PDF editor: suggest the ranges of the split tool. Writes nothing.
#[tauri::command]
pub async fn pdf_find_documents(path: String, cut: Option<f64>) -> Result<Value, String> {
    tokio::task::spawn_blocking(move || {
        crate::pdf_ops::with_operation_receipt("pdf.documents", json!({}), |_| find_in_pdf(std::path::Path::new(&path), cut),
            |found| json!({"pages": found.page_count, "documents": found.documents.len()}))
            .map(|found| json!({"ranges": found.ranges(), "found": found}))
    }).await.map_err(|e| format!("Document finder worker: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(pages: &[(usize, usize)]) -> FoundDocuments {
        FoundDocuments {
            page_count: pages.last().map_or(0, |p| p.1), pages_without_text: 0,
            documents: pages.iter().map(|&(first_page, last_page)| FoundDocument { first_page, last_page, start_probability: 1.0 }).collect(),
        }
    }

    #[test]
    fn ranges_use_the_split_syntax_and_cover_every_page_once() {
        let result = found(&[(1, 3), (4, 4), (5, 9)]);
        assert_eq!(result.ranges(), "1-3,4,5-9");
        assert_eq!(result.zero_based(), [(0, 3), (3, 4), (4, 9)]);
    }

    #[test]
    fn a_threshold_outside_the_unit_interval_is_refused() {
        for bad in [-0.1, 1.1, f64::NAN] { assert!(check_cut(Some(bad)).is_err()); }
        for good in [None, Some(0.0), Some(0.48), Some(1.0)] { assert!(check_cut(good).is_ok()); }
    }

    #[cfg(not(feature = "doc-split"))]
    #[test]
    fn other_builds_say_why_it_is_unavailable() {
        assert!(!available());
        let result = find_in_pages(&["text".into()], None, |_| panic!("no page may be loaded"));
        assert_eq!(result.unwrap_err(), UNAVAILABLE);
        assert_eq!(find_in_pdf(std::path::Path::new("x.pdf"), None).unwrap_err(), UNAVAILABLE);
    }

    /// The trained model on real pages: `CRISPSORTER_TEST_PAGECLEAVE_MODEL`
    /// names the installed `tiny.json`. Two letters of two pages each.
    #[cfg(feature = "doc-split")]
    #[test]
    #[ignore = "needs the PageCleave model"]
    fn live_model_separates_two_numbered_letters() {
        let model = std::env::var("CRISPSORTER_TEST_PAGECLEAVE_MODEL").expect("model path");
        let page = |head: &str, n: u32| format!("{head}\nThe committee reviewed the figures for the quarter and agreed the next steps in detail.\nPage {n} of 2\n");
        let texts = vec![
            page("INVOICE\nInvoice number 4711\nDate: 3 March 2024\nNorthwind Traders", 1), page("Northwind Traders continued items", 2),
            page("RENTAL AGREEMENT\nDate: 9 May 2023\nLandlord: Fabrikam Housing", 1), page("Fabrikam Housing further terms", 2),
        ];
        let blank = image::RgbImage::from_pixel(1240, 1754, image::Rgb([255, 255, 255]));
        let squares: Vec<u8> = (0..4).flat_map(|_| square(&blank).unwrap()).collect();
        let result = split_with(&model, &texts, &squares, None).unwrap();
        assert_eq!(result.ranges(), "1-2,3-4");
        assert_eq!(result.pages_without_text, 0);
        assert_eq!(split_with(&model, &texts, &squares, Some(0.0)).unwrap().ranges(), "1,2,3,4");
    }
}
