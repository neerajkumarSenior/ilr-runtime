use crate::Language;
use phf::phf_set;

/// हिंदी स्टॉपवर्ड्स - कंपाइल-टाइम परफेक्ट हैश फ़ंक्शन (O(1) लुकअप)
pub static HINDI_STOPWORDS: phf::Set<&'static str> = phf_set! {
    "का", "की", "के", "है", "हैं", "में", "पर", "से", "और", "या",
    "को", "एक", "इस", "उस", "जो", "कि", "न", "नहीं", "अगर", "तो",
    "ही", "भी", "क्या", "यह", "वह", "मैं", "तुम", "हम", "आप", "वे",
};

/// तमिल स्टॉपवर्ड्स - डुप्लिकेशन मुक्त और सुधरा हुआ संस्करण
pub static TAMIL_STOPWORDS: phf::Set<&'static str> = phf_set! {
    "மற்றும்", "இந்த", "ஒரு", "இல்", "என்", "என்பது", "கூட", "தான்",
    "தரக", "இருந்து", "உள்ளது", "உள்ளன", "இல்லை", "மட்டும்", "மட்டுமே",
    "என", "அது", "அவர்", "அவர்கள்",
};

/// अंग्रेज़ी स्टॉपवर्ड्स - सर्च और इंडेक्सिंग फ़िल्टर के लिए
pub static ENGLISH_STOPWORDS: phf::Set<&'static str> = phf_set! {
    "the", "a", "an", "and", "or", "but", "is", "am", "are", "was",
    "were", "be", "been", "being", "have", "has", "had", "do", "does",
    "did", "will", "would", "could", "should", "may", "might", "must",
    "can", "in", "on", "at", "to", "for", "of", "with", "by", "from",
    "as", "it", "this", "that", "these", "those", "i", "you", "he",
    "she", "we", "they", "what", "which", "who", "when", "where", "why",
    "more", "moore",
};

/// क्या कोई शब्द हिंदी स्टॉपवर्ड है?
#[inline]
pub fn is_hindi_stopword(word: &str) -> bool {
    HINDI_STOPWORDS.contains(word)
}

/// क्या कोई शब्द तमिल स्टॉपवर्ड है?
#[inline]
pub fn is_tamil_stopword(word: &str) -> bool {
    TAMIL_STOPWORDS.contains(word)
}

/// क्या कोई शब्द अंग्रेज़ी स्टॉपवर्ड है?
#[inline]
pub fn is_english_stopword(word: &str) -> bool {
    ENGLISH_STOPWORDS.contains(word)
}

/// भाषा के आधार पर स्टॉपवर्ड चेक करने वाला सिंगल यूनिफाइड फ़ंक्शन
#[inline]
pub fn is_stopword(word: &str, lang: &Language) -> bool {
    match lang {
        Language::Hindi => HINDI_STOPWORDS.contains(word),
        Language::Tamil => TAMIL_STOPWORDS.contains(word),
        Language::English => ENGLISH_STOPWORDS.contains(word),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hindi_stopwords() {
        assert!(is_hindi_stopword("का"));
        assert!(is_hindi_stopword("है"));
        assert!(!is_hindi_stopword("भारत"));
    }

    #[test]
    fn test_english_stopwords() {
        assert!(is_english_stopword("the"));
        assert!(is_english_stopword("is"));
        assert!(is_english_stopword("more"));
        assert!(is_english_stopword("moore"));
        assert!(!is_english_stopword("computer"));
    }

    #[test]
    fn test_tamil_stopwords() {
        assert!(is_tamil_stopword("மற்றும்"));
        assert!(is_tamil_stopword("இருந்து"));
        assert!(!is_tamil_stopword("தமிழ்"));
    }

    #[test]
    fn test_is_stopword_with_language() {
        assert!(is_stopword("the", &Language::English));
        assert!(is_stopword("இருந்து", &Language::Tamil));
        assert!(!is_stopword("computer", &Language::English));
    }
}
