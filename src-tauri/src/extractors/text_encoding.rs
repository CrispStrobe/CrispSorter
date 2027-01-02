//! Character-set detection for plain-text sources that carry no MIME header.
//!
//! Order of evidence, strongest first:
//! 1. a byte-order mark (UTF-8, UTF-16LE, UTF-16BE);
//! 2. an XML declaration's `encoding="…"` (only for input starting `<?xml`);
//! 3. BOM-less UTF-16, recognised by NUL bytes in alternating positions;
//! 4. valid UTF-8 (ASCII included);
//! 5. a statistical guess by `chardetng` over a bounded prefix, decoded with
//!    `encoding_rs` (Windows-1252, ISO-8859-x, Shift_JIS, GBK, KOI8-R, …);
//! 6. DOS code page 437/850 for text whose high bytes are the DOS umlauts
//!    between letters — `encoding_rs` has no IBM437 table, so it lives here.
//!
//! Decoding never fails: malformed sequences become U+FFFD and are reported
//! through [`Decoded::had_errors`].

use encoding_rs::Encoding;

/// Bytes fed to the statistical detector. Its guess stabilises after a few
/// kilobytes of non-ASCII text; scanning more only costs time.
const DETECT_SAMPLE_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodingEvidence {
    Bom,
    Declared,
    Utf16Heuristic,
    ValidUtf8,
    Detected,
}

#[derive(Debug, Clone)]
pub struct Decoded {
    pub text: String,
    /// WHATWG label of the encoding used, e.g. `UTF-8`, `windows-1252`,
    /// `UTF-16LE`, or `IBM437` for the in-crate DOS table.
    pub encoding: &'static str,
    pub evidence: EncodingEvidence,
    pub had_errors: bool,
}

impl Decoded {
    /// Tag recorded on the document when the source was not plain UTF-8, so
    /// a mis-detection is visible and searchable (`extraction:encoding-…`).
    pub fn tag(&self) -> Option<String> {
        (self.encoding != "UTF-8" || self.evidence == EncodingEvidence::Bom)
            .then(|| format!("extraction:encoding-{}", self.encoding.to_ascii_lowercase()))
    }
}

pub fn decode_text(bytes: &[u8]) -> Decoded {
    if let Some((encoding, skip)) = Encoding::for_bom(bytes) {
        return decode_with(encoding, &bytes[skip..], EncodingEvidence::Bom);
    }
    if let Some(encoding) = xml_declared_encoding(bytes) {
        return decode_with(encoding, bytes, EncodingEvidence::Declared);
    }
    if let Some(encoding) = utf16_without_bom(bytes) {
        return decode_with(encoding, bytes, EncodingEvidence::Utf16Heuristic);
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return Decoded { text: text.to_owned(), encoding: "UTF-8", evidence: EncodingEvidence::ValidUtf8, had_errors: false };
    }
    decode_undeclared_non_utf8(bytes)
}

/// Statistical fallback for input already known not to be valid UTF-8. Shared
/// with the HTML reader for pages that declare no charset.
pub fn decode_undeclared_non_utf8(bytes: &[u8]) -> Decoded {
    if looks_like_dos_codepage(bytes) {
        return Decoded { text: decode_cp437(bytes), encoding: "IBM437", evidence: EncodingEvidence::Detected, had_errors: false };
    }
    let encoding = guess(bytes);
    decode_with(encoding, bytes, EncodingEvidence::Detected)
}

fn guess(bytes: &[u8]) -> &'static Encoding {
    let sample = &bytes[..bytes.len().min(DETECT_SAMPLE_BYTES)];
    let mut detector = chardetng::EncodingDetector::new(chardetng::Iso2022JpDetection::Deny);
    detector.feed(sample, sample.len() == bytes.len());
    // The caller has already ruled out UTF-8; a truncated sample can end in
    // the middle of a multi-byte sequence, which must not tip the guess.
    let encoding = detector.guess(None, chardetng::Utf8Detection::Deny);
    if encoding == encoding_rs::UTF_8 { encoding_rs::WINDOWS_1252 } else { encoding }
}

fn decode_with(encoding: &'static Encoding, bytes: &[u8], evidence: EncodingEvidence) -> Decoded {
    let (text, had_errors) = encoding.decode_without_bom_handling(bytes);
    Decoded { text: text.into_owned(), encoding: encoding.name(), evidence, had_errors }
}

fn xml_declared_encoding(bytes: &[u8]) -> Option<&'static Encoding> {
    if !bytes.starts_with(b"<?xml") {
        return None;
    }
    let head = &bytes[..bytes.len().min(256)];
    let end = head.windows(2).position(|w| w == b"?>")?;
    let decl = std::str::from_utf8(&head[..end]).ok()?;
    let rest = &decl[decl.find("encoding")? + "encoding".len()..];
    let rest = rest.trim_start().strip_prefix('=')?.trim_start();
    let quote = rest.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    let label = &rest[1..][..rest[1..].find(quote)?];
    // A declaration of UTF-16 inside an ASCII-compatible byte stream is a lie
    // the parser could not have read; ignore it rather than garble the text.
    Encoding::for_label(label.as_bytes()).filter(|e| e.is_ascii_compatible())
}

/// UTF-16 without a BOM shows up as NUL bytes in every second position for
/// Latin text. Require a clear majority so binary-ish ASCII is not captured.
fn utf16_without_bom(bytes: &[u8]) -> Option<&'static Encoding> {
    let sample = &bytes[..bytes.len().min(4096) & !1];
    if sample.len() < 8 {
        return None;
    }
    let pairs = sample.len() / 2;
    let (mut even_nul, mut odd_nul) = (0usize, 0usize);
    for pair in sample.chunks_exact(2) {
        if pair[0] == 0 && pair[1] != 0 { even_nul += 1; }
        if pair[1] == 0 && pair[0] != 0 { odd_nul += 1; }
    }
    if odd_nul * 10 >= pairs * 7 && even_nul * 20 <= pairs {
        Some(encoding_rs::UTF_16LE)
    } else if even_nul * 10 >= pairs * 7 && odd_nul * 20 <= pairs {
        Some(encoding_rs::UTF_16BE)
    } else {
        None
    }
}

/// DOS code page 437 (and 850, which shares these positions): German and
/// Nordic letters sit at 0x81–0x9A and ß at 0xE1. In Windows-1252 those bytes
/// are punctuation, rarely used letters or undefined, so text where they sit
/// between ASCII letters — and no Latin-1 letter does — is DOS text.
fn looks_like_dos_codepage(bytes: &[u8]) -> bool {
    const DOS_LETTERS: &[u8] = &[0x81, 0x84, 0x86, 0x87, 0x8E, 0x8F, 0x91, 0x92, 0x94, 0x99, 0x9A, 0xA4, 0xA5, 0xE1];
    let sample = &bytes[..bytes.len().min(DETECT_SAMPLE_BYTES)];
    let (mut dos, mut latin1) = (0usize, 0usize);
    for (index, &byte) in sample.iter().enumerate() {
        if byte < 0x80 { continue; }
        let before = index.checked_sub(1).map(|i| sample[i]);
        let after = sample.get(index + 1).copied();
        let letter_before = before.is_some_and(|b| b.is_ascii_alphabetic());
        let letter_after = after.is_some_and(|b| b.is_ascii_alphabetic());
        // Windows-1252 quotes („ “ ”) share these positions but touch a
        // letter on one side only; a DOS umlaut sits inside the word.
        if DOS_LETTERS.contains(&byte) && letter_before && letter_after {
            dos += 1;
        } else if (letter_before || letter_after) && !DOS_LETTERS.contains(&byte) && byte >= 0xC0 && byte != 0xD7 && byte != 0xF7 {
            latin1 += 1;
        }
    }
    dos >= 2 && latin1 == 0
}

fn decode_cp437(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| if b < 0x80 { b as char } else { CP437_HIGH[(b - 0x80) as usize] }).collect()
}

const CP437_HIGH: [char; 128] = [
    'Ç', 'ü', 'é', 'â', 'ä', 'à', 'å', 'ç', 'ê', 'ë', 'è', 'ï', 'î', 'ì', 'Ä', 'Å',
    'É', 'æ', 'Æ', 'ô', 'ö', 'ò', 'û', 'ù', 'ÿ', 'Ö', 'Ü', '¢', '£', '¥', '₧', 'ƒ',
    'á', 'í', 'ó', 'ú', 'ñ', 'Ñ', 'ª', 'º', '¿', '⌐', '¬', '½', '¼', '¡', '«', '»',
    '░', '▒', '▓', '│', '┤', '╡', '╢', '╖', '╕', '╣', '║', '╗', '╝', '╜', '╛', '┐',
    '└', '┴', '┬', '├', '─', '┼', '╞', '╟', '╚', '╔', '╩', '╦', '╠', '═', '╬', '╧',
    '╨', '╤', '╥', '╙', '╘', '╒', '╓', '╫', '╪', '┘', '┌', '█', '▄', '▌', '▐', '▀',
    'α', 'ß', 'Γ', 'π', 'Σ', 'σ', 'µ', 'τ', 'Φ', 'Θ', 'Ω', 'δ', '∞', 'φ', 'ε', '∩',
    '≡', '±', '≥', '≤', '⌠', '⌡', '÷', '≈', '°', '∙', '·', '√', 'ⁿ', '²', '■', '\u{a0}',
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boms_select_their_encoding_and_are_stripped() {
        let utf8 = decode_text(b"\xEF\xBB\xBFcaf\xC3\xA9");
        assert_eq!((utf8.text.as_str(), utf8.encoding, utf8.evidence), ("café", "UTF-8", EncodingEvidence::Bom));
        let le: Vec<u8> = [0xFF, 0xFE].into_iter().chain("Grüße".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        assert_eq!(decode_text(&le).text, "Grüße");
        assert_eq!(decode_text(&le).encoding, "UTF-16LE");
        let be: Vec<u8> = [0xFE, 0xFF].into_iter().chain("Grüße".encode_utf16().flat_map(u16::to_be_bytes)).collect();
        assert_eq!(decode_text(&be).text, "Grüße");
    }

    #[test]
    fn bomless_utf16_is_recognised_from_its_nul_pattern() {
        let le: Vec<u8> = "Protokoll vom Montag\r\n".encode_utf16().flat_map(u16::to_le_bytes).collect();
        let decoded = decode_text(&le);
        assert_eq!(decoded.text, "Protokoll vom Montag\r\n");
        assert_eq!(decoded.evidence, EncodingEvidence::Utf16Heuristic);
    }

    #[test]
    fn valid_utf8_is_kept_and_untagged() {
        let decoded = decode_text("東京 café".as_bytes());
        assert_eq!(decoded.text, "東京 café");
        assert_eq!(decoded.tag(), None);
    }

    #[test]
    fn windows_1252_text_is_detected() {
        let decoded = decode_text(b"Gr\xfc\xdfe aus K\xf6ln, sch\xf6ne Stra\xdfe \x84zitiert\x93 \x80 5");
        assert_eq!(decoded.text, "Grüße aus Köln, schöne Straße „zitiert“ € 5");
        assert_eq!(decoded.encoding, "windows-1252");
        assert_eq!(decoded.tag().as_deref(), Some("extraction:encoding-windows-1252"));
    }

    #[test]
    fn dos_umlauts_decode_as_code_page_437() {
        let decoded = decode_text(b"Gr\x81\xe1e aus K\x94ln, sch\x94ne Stra\xe1e");
        assert_eq!(decoded.text, "Grüße aus Köln, schöne Straße");
        assert_eq!(decoded.encoding, "IBM437");
    }

    #[test]
    fn xml_declaration_wins_over_guessing() {
        let decoded = decode_text(b"<?xml version=\"1.0\" encoding=\"ISO-8859-15\"?><a>\xa4 caf\xe9</a>");
        assert!(decoded.text.contains("€ café"), "{}", decoded.text);
        assert_eq!(decoded.evidence, EncodingEvidence::Declared);
    }

    #[test]
    fn cyrillic_single_byte_text_is_not_forced_into_latin() {
        // "Привет мир, это проверка кодировки" in windows-1251.
        let bytes = encoding_rs::WINDOWS_1251.encode("Привет мир, это проверка кодировки текста").0.into_owned();
        let decoded = decode_text(&bytes);
        assert_eq!(decoded.text, "Привет мир, это проверка кодировки текста");
    }
}
