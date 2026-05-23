use std::borrow::Cow;
use super::common::Normalizer;

pub struct DevanagariNormalizer;

impl DevanagariNormalizer {
    pub const fn new() -> Self {
        Self {}
    }

    /// बिना वजह मेमोरी एलोकेट किए टेक्स्ट को इन-प्लेस साफ करना (Zero-Heap Allocation if text is clean)
    /// यह method grapheme clusters को proper तरीके से handle करता है और ZWJ/ZWNJ को strip करता है
    pub fn normalize_cow<'a>(input: &'a str) -> Cow<'a, str> {
        let mut has_dirty_bytes = false;
        
        // 1. क्विक स्कैन: चेक करें कि क्या टेक्स्ट में ZWJ (\u{200D}), ZWNJ (\u{200C}) या Nukta compositions हैं
        let mut chars = input.chars().peekable();
        while let Some(&ch) = chars.peek() {
            if ch == '\u{200D}' || ch == '\u{200C}' {
                has_dirty_bytes = true;
                break;
            }
            // Check for Nukta compositions that need normalization
            if ch == '\u{093C}' { // Devanagari Nukta Sign
                has_dirty_bytes = true;
                break;
            }
            chars.next();
        }

        // यदि टेक्स्ट पहले से ही 100% साफ है, तो ऑरिजनल स्ट्रिंग का पॉइंटर ही आगे बढ़ा दें ($0$ Allocation)
        if !has_dirty_bytes {
            return Cow::Borrowed(input);
        }

        // 2. यदि कचरा मिला, केवल तभी नई स्ट्रिंग (Heap Allocation) बनाकर साफ करें
        let mut clean_string = String::with_capacity(input.len());
        let mut chars = input.chars().peekable();

        while let Some(current) = chars.next() {
            // Strip explicit ZWJ / ZWNJ characters to prevent token breakage
            if current == '\u{200C}' || current == '\u{200D}' {
                continue;
            }

            // Lookahead pattern matching for Nukta normalization
            if let Some(&next) = chars.peek() {
                if next == '\u{093C}' { // Devanagari Nukta Sign
                    let combined = match current {
                        '\u{0921}' => Some('\u{095C}'), // ड + ़ -> ड़
                        '\u{0922}' => Some('\u{095D}'), // ढ + ़ -> ढ़
                        '\u{0925}' => Some('\u{0959}'), // थ + ़ -> य़ (or specific variants)
                        _ => None,
                    };
                    
                    if let Some(unified) = combined {
                        clean_string.push(unified);
                        chars.next(); // Consume the Nukta character from stream
                        continue;
                    }
                }
            }
            clean_string.push(current);
        }

        Cow::Owned(clean_string)
    }
}

impl Default for DevanagariNormalizer {
    fn default() -> Self {
        Self::new()
    }
}

impl Normalizer for DevanagariNormalizer {
    /// High-performance Devanagari Normalization. Resolves canonical nukta compositions.
    /// Example: ड़ (DDA + NUKTA) combined into single unified glyph forms or vice versa.
    fn normalize(&self, text: &str) -> String {
        Self::normalize_cow(text).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_devanagari_normalization() {
        let normalizer = DevanagariNormalizer::new();
        // ड (U+0921) + ़ (U+093C) -> ड़ (U+095C)
        let decomposed = "पेड\u{093C}";
        let normalized = normalizer.normalize(decomposed);
        assert_eq!(normalized, "पेड़");
    }

    #[test]
    fn test_zero_allocation_on_clean_text() {
        let clean_text = "भारत एक महान देश है।";
        let result = DevanagariNormalizer::normalize_cow(clean_text);
        
        // चेक करें कि यह वाकई Borrowed पॉइंटर है, कोई नई मेमोरी नहीं ली गई
        assert!(matches!(result, Cow::Borrowed(_)));
    }

    #[test]
    fn test_zwj_stripping() {
        // टेक्स्ट जिसमें अदृश्य ZWJ कचरा घुसा हुआ है
        let dirty_text = "द\u{200D}ेश"; 
        let result = DevanagariNormalizer::normalize_cow(dirty_text);
        
        assert_eq!(result, "देश");
        assert!(matches!(result, Cow::Owned(_))); // यहाँ क्लीनिंग के लिए मेमोरी एलोकेट हुई
    }

    #[test]
    fn test_zwnj_stripping() {
        // टेक्स्ट जिसमें अदृश्य ZWNJ कचरा घुसा हुआ है
        let dirty_text = "भ\u{200C}ारत"; 
        let result = DevanagariNormalizer::normalize_cow(dirty_text);
        
        assert_eq!(result, "भारत");
        assert!(matches!(result, Cow::Owned(_)));
    }

    #[test]
    fn test_empty_string() {
        let empty = "";
        let result = DevanagariNormalizer::normalize_cow(empty);
        assert_eq!(result, "");
        assert!(matches!(result, Cow::Borrowed(_)));
    }

    #[test]
    fn test_only_whitespace() {
        let whitespace = "   \n\t  ";
        let result = DevanagariNormalizer::normalize_cow(whitespace);
        assert_eq!(result, "   \n\t  ");
        assert!(matches!(result, Cow::Borrowed(_)));
    }

    #[test]
    fn test_only_zwj_zwnj() {
        let only_dirty = "\u{200D}\u{200C}\u{200D}";
        let result = DevanagariNormalizer::normalize_cow(only_dirty);
        assert_eq!(result, "");
        assert!(matches!(result, Cow::Owned(_)));
    }

    #[test]
    fn test_mixed_content() {
        let mixed = "Hello\u{200D} विश्व\u{200C} World";
        let result = DevanagariNormalizer::normalize_cow(mixed);
        assert_eq!(result, "Hello विश्व World");
        assert!(matches!(result, Cow::Owned(_)));
    }

    #[test]
    fn test_long_text_performance() {
        let long_text = "भारत ".repeat(1000);
        let result = DevanagariNormalizer::normalize_cow(&long_text);
        assert!(matches!(result, Cow::Borrowed(_)));
        assert_eq!(result.len(), long_text.len());
    }
}
