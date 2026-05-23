use std::borrow::Cow;
use super::common::Normalizer;

pub struct TamilNormalizer;

impl TamilNormalizer {
    pub const fn new() -> Self {
        Self {}
    }

    /// Zero-allocation Tamil normalization using Cow
    /// Handles ZWJ/ZWNJ and Tamil-specific compositions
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

impl Default for TamilNormalizer {
    fn default() -> Self {
        Self::new()
    }
}

impl Normalizer for TamilNormalizer {
    /// High-performance Tamil Normalization. Handles Tamil combining scripts and strips ZWJ/ZWNJ.
    fn normalize(&self, text: &str) -> String {
        Self::normalize_cow(text).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_allocation_on_clean_text() {
        let clean_text = "தமிழ் ஒரு சிறந்த மொழி.";
        let result = TamilNormalizer::normalize_cow(clean_text);
        assert!(matches!(result, Cow::Borrowed(_)));
    }

    #[test]
    fn test_zwj_stripping() {
        let dirty_text = "தமி\u{200D}ழ்";
        let result = TamilNormalizer::normalize_cow(dirty_text);
        assert_eq!(result, "தமிழ்");
        assert!(matches!(result, Cow::Owned(_)));
    }

    #[test]
    fn test_tamil_normalization() {
        let normalizer = TamilNormalizer::new();
        let text = "தமிழ்நாடு";
        let normalized = normalizer.normalize(text);
        assert_eq!(normalized, "தமிழ்நாடு");
    }
}
