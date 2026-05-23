use super::flags::PhoneticFlags;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum VowelLength {
    NotApplicable = 0,
    Short = 1,
    Long = 2,
    Pluta = 3, // Highly elongated native sound (जैसे ओ३म्)
}

/// The atomic block of the Indic Language Runtime.
/// Total Size: 8 Bytes (4 bytes codepoint + 1 byte flags + 1 byte vowel length + 2 bytes padding/alignment).
/// Passes completely via registers. Zero heap allocation overhead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct PhoneticToken {
    pub codepoint: u32,
    pub flags: PhoneticFlags,
    pub vowel_length: VowelLength,
}

impl PhoneticToken {
    #[inline]
    pub const fn new(codepoint: u32, flags: PhoneticFlags, vowel_length: VowelLength) -> Self {
        Self {
            codepoint,
            flags,
            vowel_length,
        }
    }
}
