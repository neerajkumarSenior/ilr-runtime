use bitflags::bitflags;

bitflags! {
    /// 1-Byte representation of fine-grained Indic phonetic features.
    /// No heap footprint, lightning-fast bitwise manipulation.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct PhoneticFlags: u8 {
        const VOICED        = 0b0000_0001;
        const ASPIRATED     = 0b0000_0010;
        const NASALIZED     = 0b0000_0100; // अनुस्वार / चंद्रबिंदु
        const RETROFLEX     = 0b0000_1000; // मूर्धन्य (ट, ठ, ड, ढ)
        const GEMINATE      = 0b0001_0000; // द्वित्व व्यंजन (च्च, ट्ट)
        const SCHWA_DELETED = 0b0010_0000; // Schwa deletion flag
        const NUKTA         = 0b0100_0000; // Modified sound (क़, ख़, ग़)
        const IS_VOWEL      = 0b1000_0000; // Vowel vs Consonant differentiator
    }
}
