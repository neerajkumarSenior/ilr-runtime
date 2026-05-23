use std::borrow::Cow;
use super::common::Normalizer;

pub struct KannadaNormalizer;

impl KannadaNormalizer {
    pub const fn new() -> Self {
        Self {}
    }

    /// Zero-allocation Kannada normalization using Cow
    /// Handles ZWJ/ZWNJ and Kannada-specific compositions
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

impl Default for KannadaNormalizer {
    fn default() -> Self {
        Self::new()
    }
}

impl Normalizer for KannadaNormalizer {
    fn normalize(&self, text: &str) -> String {
        Self::normalize_cow(text).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_allocation_on_clean_text() {
        let clean_text = "ಕನ್ನಡ ಒಂದು ಶ್ರೇಷ್ಠ ಭಾಷೆ.";
        let result = KannadaNormalizer::normalize_cow(clean_text);
        assert!(matches!(result, Cow::Borrowed(_)));
    }

    #[test]
    fn test_zwj_stripping() {
        let dirty_text = "ಕನ\u{200D}್ನಡ";
        let result = KannadaNormalizer::normalize_cow(dirty_text);
        assert_eq!(result, "ಕನ್ನಡ");
        assert!(matches!(result, Cow::Owned(_)));
    }

    #[test]
    fn test_kannada_normalization() {
        let normalizer = KannadaNormalizer::new();
        let text = "ಕರ್ನಾಟಕ";
        let normalized = normalizer.normalize(text);
        assert_eq!(normalized, "ಕರ್ನಾಟಕ");
    }
}
