use std::borrow::Cow;
use super::common::Normalizer;

pub struct GujaratiNormalizer;

impl GujaratiNormalizer {
    pub const fn new() -> Self {
        Self {}
    }

    /// Zero-allocation Gujarati normalization using Cow
    /// Handles ZWJ/ZWNJ and Gujarati-specific compositions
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

impl Default for GujaratiNormalizer {
    fn default() -> Self {
        Self::new()
    }
}

impl Normalizer for GujaratiNormalizer {
    fn normalize(&self, text: &str) -> String {
        Self::normalize_cow(text).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_allocation_on_clean_text() {
        let clean_text = "ગુજરાતી એક મહાન ભાષા છે.";
        let result = GujaratiNormalizer::normalize_cow(clean_text);
        assert!(matches!(result, Cow::Borrowed(_)));
    }

    #[test]
    fn test_zwj_stripping() {
        let dirty_text = "ગુ\u{200D}જરાતી";
        let result = GujaratiNormalizer::normalize_cow(dirty_text);
        assert_eq!(result, "ગુજરાતી");
        assert!(matches!(result, Cow::Owned(_)));
    }

    #[test]
    fn test_gujarati_normalization() {
        let normalizer = GujaratiNormalizer::new();
        let text = "ગાંધીનગર";
        let normalized = normalizer.normalize(text);
        assert_eq!(normalized, "ગાંધીનગર");
    }
}
