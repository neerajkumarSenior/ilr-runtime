#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IndicScript {
    Devanagari,
    Bengali,
    Gurmukhi,
    Gujarati,
    Oriya,
    Tamil,
    Telugu,
    Kannada,
    Malayalam,
    Unknown,
}

/// Returns the specific Indic script type based on the Unicode Block range.
#[inline]
pub const fn detect_script_of_char(c: char) -> IndicScript {
    let cp = c as u32;
    match cp {
        0x08A0..=0x08FF => IndicScript::Unknown, // Arabic extended
        0x0900..=0x097F => IndicScript::Devanagari,
        0x0980..=0x09FF => IndicScript::Bengali,
        0x0A00..=0x0A7F => IndicScript::Gurmukhi,
        0x0A80..=0x0AFF => IndicScript::Gujarati,
        0x0B00..=0x0B7F => IndicScript::Oriya,
        0x0B80..=0x0BFF => IndicScript::Tamil,
        0x0C00..=0x0C7F => IndicScript::Telugu,
        0x0C80..=0x0CFF => IndicScript::Kannada,
        0x0D00..=0x0D7F => IndicScript::Malayalam,
        _ => IndicScript::Unknown,
    }
}
