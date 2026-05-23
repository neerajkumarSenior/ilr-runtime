pub trait Normalizer {
    /// Normalizes text in-place if possible or returns a processed version.
    fn normalize(&self, text: &str) -> String;
}

/// Generic Unicode normalization wrappers if required under standard layers.
#[inline]
pub fn strip_zwj_zwnj(c: char) -> bool {
    let cp = c as u32;
    cp == 0x200C || cp == 0x200D
}
