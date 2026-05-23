use super::unicode::{detect_script_of_char, IndicScript};
use crate::Language;

/// Detects the dominant script in a text sample by inspecting the first few valid Indic characters.
/// Fast and zero-allocation.
pub fn detect_dominant_script(text: &str) -> IndicScript {
    for c in text.chars() {
        let script = detect_script_of_char(c);
        if script != IndicScript::Unknown {
            return script; // Short-circuit on first matched native block
        }
    }
    IndicScript::Unknown
}

/// Detects the likely language for the given text based on the dominant Indic script.
/// Returns `None` for unsupported or unknown scripts.
#[inline]
pub fn detect_language(text: &str) -> Option<Language> {
    match detect_dominant_script(text) {
        IndicScript::Devanagari => Some(Language::Hindi),
        IndicScript::Tamil => Some(Language::Tamil),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_script_detection() {
        assert_eq!(detect_dominant_script("भारत"), IndicScript::Devanagari);
        assert_eq!(detect_dominant_script("বাংলা"), IndicScript::Bengali);
        assert_eq!(detect_dominant_script("தமிழ்"), IndicScript::Tamil);
        assert_eq!(detect_dominant_script("English text"), IndicScript::Unknown);
    }

    #[test]
    fn test_language_detection() {
        assert_eq!(detect_language("भारत"), Some(Language::Hindi));
        assert_eq!(detect_language("தமிழ்"), Some(Language::Tamil));
        assert_eq!(detect_language("Hello world"), None);
    }
}
