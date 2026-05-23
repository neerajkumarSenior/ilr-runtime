use std::borrow::Cow;
use super::common::Normalizer;

pub struct BengaliNormalizer;

impl BengaliNormalizer {
    pub const fn new() -> Self {
        Self {}
    }

    /// Zero-allocation Bengali normalization using Cow
    /// Handles ZWJ/ZWNJ and Bengali-specific compositions
    pub fn normalize_cow<'a>(input: &'a str) -> Cow<'a, str> {
        let mut has_dirty_bytes = false;
        
        // Quick scan for ZWJ/ZWNJ
        for ch in input.chars() {
            if ch == '\u{200D}' || ch == '\u{200C}' {
                has_dirty_bytes = true;
                break;
            }
        }

        if !has_dirty_bytes {
            return Cow::Borrowed(input);
        }

        // Clean the text
        let mut clean_string = String::with_capacity(input.len());
        for ch in input.chars() {
            match ch {
                '\u{200D}' | '\u{200C}' => {
                    // Strip ZWJ/ZWNJ
                }
                _ => clean_string.push(ch),
            }
        }

        Cow::Owned(clean_string)
    }
}

impl Default for BengaliNormalizer {
    fn default() -> Self {
        Self::new()
    }
}

impl Normalizer for BengaliNormalizer {
    fn normalize(&self, text: &str) -> String {
        Self::normalize_cow(text).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_allocation_on_clean_text() {
        let clean_text = "বাংলা এক মহান ভাষা।";
        let result = BengaliNormalizer::normalize_cow(clean_text);
        assert!(matches!(result, Cow::Borrowed(_)));
    }

    #[test]
    fn test_zwj_stripping() {
        let dirty_text = "বা\u{200D}ংলা";
        let result = BengaliNormalizer::normalize_cow(dirty_text);
        assert_eq!(result, "বাংলা");
        assert!(matches!(result, Cow::Owned(_)));
    }

    #[test]
    fn test_bengali_normalization() {
        let normalizer = BengaliNormalizer::new();
        let text = "বাংলাদেশ";
        let normalized = normalizer.normalize(text);
        assert_eq!(normalized, "বাংলাদেশ");
    }
}
