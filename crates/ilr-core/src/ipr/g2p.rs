use crate::ipr::schwa::apply_schwa_deletion;
use crate::ipr::types::{PhonemeGraph, PhonemeNode, PhonemeClass};

/// चेक करता है कि क्या कैरेक्टर देवनागरी व्यंजन है
#[inline]
pub fn is_char_consonant(c: char) -> bool {
    let cp = c as u32;
    (0x0915..=0x0939).contains(&cp) || cp == 0x0950 || (0x0958..=0x095F).contains(&cp) || cp == 0x0929
}

/// चेक करता है कि क्या कैरेक्टर देवनागरी मात्रा (Dependent Vowel) है
#[inline]
pub fn is_char_matra(c: char) -> bool {
    let cp = c as u32;
    (0x093E..=0x094C).contains(&cp) || cp == 0x0962 || cp == 0x0963 || (0x0945..=0x094A).contains(&cp)
}

/// मूल देवनागरी कैरेक्टर को PhonemeNode में मैप करता है (न्यूक्ता मुक्त)
pub fn char_to_phoneme(c: char) -> Option<PhonemeNode> {
    match c {
        // स्वतंत्र स्वर (Independent Vowels)
        // ध्यान दें: इनका क्लास Vowel है, पर हम चाहें तो इनके वेट से ट्रैकिंग आसान कर सकते हैं
        'अ' => Some(PhonemeNode::new("a", PhonemeClass::Vowel, 5)),
        'आ' => Some(PhonemeNode::new("aa", PhonemeClass::Vowel, 6)),
        'इ' => Some(PhonemeNode::new("i", PhonemeClass::Vowel, 5)),
        'ई' => Some(PhonemeNode::new("ii", PhonemeClass::Vowel, 6)),
        'उ' => Some(PhonemeNode::new("u", PhonemeClass::Vowel, 5)),
        'ऊ' => Some(PhonemeNode::new("uu", PhonemeClass::Vowel, 6)),
        'ऋ' => Some(PhonemeNode::new("ri", PhonemeClass::Vowel, 5)),
        'ए' => Some(PhonemeNode::new("e", PhonemeClass::Vowel, 6)),
        'ऐ' => Some(PhonemeNode::new("ai", PhonemeClass::Vowel, 7)),
        'ओ' => Some(PhonemeNode::new("o", PhonemeClass::Vowel, 6)),
        'औ' => Some(PhonemeNode::new("au", PhonemeClass::Vowel, 7)),

        // व्यंजन (Consonants)
        'क' => Some(PhonemeNode::new("K", PhonemeClass::Consonant, 4)),
        'ख' => Some(PhonemeNode::new("KH", PhonemeClass::Consonant, 4)),
        'ग' => Some(PhonemeNode::new("G", PhonemeClass::Consonant, 4)),
        'घ' => Some(PhonemeNode::new("GH", PhonemeClass::Consonant, 4)),
        'ङ' => Some(PhonemeNode::new("NG", PhonemeClass::Consonant, 3)),
        
        'च' => Some(PhonemeNode::new("CH", PhonemeClass::Consonant, 4)),
        'छ' => Some(PhonemeNode::new("CHH", PhonemeClass::Consonant, 4)),
        'ज' => Some(PhonemeNode::new("J", PhonemeClass::Consonant, 4)),
        'झ' => Some(PhonemeNode::new("JH", PhonemeClass::Consonant, 4)),
        'ञ' => Some(PhonemeNode::new("NY", PhonemeClass::Consonant, 3)),

        'ट' => Some(PhonemeNode::new("T", PhonemeClass::Consonant, 4)),
        'ठ' => Some(PhonemeNode::new("TH", PhonemeClass::Consonant, 4)),
        'ड' => Some(PhonemeNode::new("D", PhonemeClass::Consonant, 4)),
        'ढ' => Some(PhonemeNode::new("DH", PhonemeClass::Consonant, 4)),
        'ण' => Some(PhonemeNode::new("N", PhonemeClass::Consonant, 3)),

        'त' => Some(PhonemeNode::new("t", PhonemeClass::Consonant, 4)),
        'थ' => Some(PhonemeNode::new("th", PhonemeClass::Consonant, 4)),
        'द' => Some(PhonemeNode::new("d", PhonemeClass::Consonant, 4)),
        'ध' => Some(PhonemeNode::new("dh", PhonemeClass::Consonant, 4)),
        'न' => Some(PhonemeNode::new("n", PhonemeClass::Consonant, 3)),

        'प' => Some(PhonemeNode::new("P", PhonemeClass::Consonant, 4)),
        'फ' => Some(PhonemeNode::new("PH", PhonemeClass::Consonant, 4)),
        'ब' => Some(PhonemeNode::new("B", PhonemeClass::Consonant, 4)),
        'भ' => Some(PhonemeNode::new("BH", PhonemeClass::Consonant, 4)),
        'म' => Some(PhonemeNode::new("M", PhonemeClass::Nasal, 3)),

        'य' => Some(PhonemeNode::new("Y", PhonemeClass::Consonant, 2)),
        'र' => Some(PhonemeNode::new("R", PhonemeClass::Consonant, 2)),
        'ल' => Some(PhonemeNode::new("L", PhonemeClass::Consonant, 2)),
        'व' => Some(PhonemeNode::new("V", PhonemeClass::Consonant, 2)),
        
        'श' => Some(PhonemeNode::new("SH", PhonemeClass::Fricative, 3)),
        'ष' => Some(PhonemeNode::new("SH", PhonemeClass::Fricative, 3)),
        'स' => Some(PhonemeNode::new("S", PhonemeClass::Fricative, 3)),
        'ह' => Some(PhonemeNode::new("H", PhonemeClass::Fricative, 3)),

        _ => None,
    }
}

/// मात्राओं को PhonemeNode में मैप करता है
pub fn matra_to_phoneme(c: char) -> Option<PhonemeNode> {
    match c {
        'ा' => Some(PhonemeNode::new("aa", PhonemeClass::Vowel, 2)),
        'ि' => Some(PhonemeNode::new("i", PhonemeClass::Vowel, 1)),
        'ी' => Some(PhonemeNode::new("ii", PhonemeClass::Vowel, 2)),
        'ु' => Some(PhonemeNode::new("u", PhonemeClass::Vowel, 1)),
        'ू' => Some(PhonemeNode::new("uu", PhonemeClass::Vowel, 2)),
        'ृ' => Some(PhonemeNode::new("ri", PhonemeClass::Vowel, 1)),
        'े' => Some(PhonemeNode::new("e", PhonemeClass::Vowel, 2)),
        'ै' => Some(PhonemeNode::new("ai", PhonemeClass::Vowel, 3)),
        'ो' => Some(PhonemeNode::new("o", PhonemeClass::Vowel, 2)),
        'ौ' => Some(PhonemeNode::new("au", PhonemeClass::Vowel, 3)),
        _ => None,
    }
}

/// कनवर्टर पाइपलाइन - न्यूक्ता और कंपार्टमेंट्स को सटीक हैंडल करने वाला फ़ंक्शन
pub fn word_to_ipr(word: &str) -> PhonemeGraph<'_> {
    let mut graph = PhonemeGraph::new(word);
    let chars: Vec<char> = word.chars().collect();
    let mut i = 0;
    let len = chars.len();

    while i < len {
        let current = chars[i];
        
        if is_char_consonant(current) {
            if let Some(mut cons_node) = char_to_phoneme(current) {
                let mut offset = 1;
                
                // 1. डायनामिक न्यूक्ता डिटेक्शन (U+093C)
                // अगर व्यंजन के ठीक बाद न्यूक्ता है, तो लुकअप मोडिफ़ाई करें
                if i + offset < len && chars[i + offset] == '\u{093C}' {
                    match current {
                        'क' => cons_node = PhonemeNode::new("K", PhonemeClass::Consonant, 4), // या 'Q' ध्वनि जैसी आपकी सेटिंग
                        'ख' => cons_node = PhonemeNode::new("KH", PhonemeClass::Consonant, 4),
                        'ज' => cons_node = PhonemeNode::new("J", PhonemeClass::Consonant, 4),  // 'Z' ध्वनि के लिए
                        'ड' => cons_node = PhonemeNode::new("R", PhonemeClass::Consonant, 2),  // 'ड़'
                        'ढ' => cons_node = PhonemeNode::new("RH", PhonemeClass::Consonant, 2), // 'ढ़'
                        'फ' => cons_node = PhonemeNode::new("PH", PhonemeClass::Consonant, 4), // 'फ़'
                        _ => {}
                    }
                    offset += 1; // न्यूक्ता को स्किप करें
                }
                
                // 2. हलंत या मात्रा चेकिंग
                if i + offset < len && chars[i + offset] == '\u{094D}' {
                    // हलंत: अंतर्निहित 'अ' (Implicit Schwa) को मार देता है
                    let _ = graph.push_node(cons_node);
                    i += offset + 1;
                } else if i + offset < len && is_char_matra(chars[i + offset]) {
                    // मात्रा: अंतर्निहित 'अ' की जगह लेती है
                    let _ = graph.push_node(cons_node);
                    if let Some(vowel_node) = matra_to_phoneme(chars[i + offset]) {
                        let _ = graph.push_node(vowel_node);
                    }
                    i += offset + 1;
                } else {
                    // सामान्य व्यंजन: व्यंजन + अंतर्निहित श्वा (Implicit Schwa)
                    let _ = graph.push_node(cons_node);
                    // पहचान के लिए अंतर्निहित श्वा का वेट 1 रख रहे हैं, स्वतंत्र 'अ' का 5 है
                    let schwa_node = PhonemeNode::new("a", PhonemeClass::Vowel, 1); 
                    let _ = graph.push_node(schwa_node);
                    i += offset;
                }
            } else {
                i += 1;
            }
        } else if is_char_matra(current) {
            if let Some(vowel_node) = matra_to_phoneme(current) {
                let _ = graph.push_node(vowel_node);
            }
            i += 1;
        } else if current == '\u{094D}' {
            i += 1;
        } else if current == '\u{0902}' {
            // अनुस्वार
            let nasal_node = PhonemeNode::new("N", PhonemeClass::Nasal, 2);
            let _ = graph.push_node(nasal_node);
            i += 1;
        } else if current == '\u{0901}' {
            // चंद्रबिंदु
            if graph.len > 0 {
                let last = &mut graph.nodes[graph.len - 1];
                if last.class == PhonemeClass::Vowel {
                    last.weight += 1;
                }
            }
            i += 1;
        } else if current == '\u{0903}' {
            // विसर्ग
            let visarga_node = PhonemeNode::new("H", PhonemeClass::Fricative, 2);
            let _ = graph.push_node(visarga_node);
            i += 1;
        } else {
            // स्वतंत्र स्वर और अन्य कैरेक्टर्स
            if let Some(node) = char_to_phoneme(current) {
                let _ = graph.push_node(node);
            }
            i += 1;
        }
    }

    graph
}

pub fn word_to_ipr_with_schwa(word: &str) -> PhonemeGraph<'_> {
    let mut graph = word_to_ipr(word);
    apply_schwa_deletion(&mut graph);
    graph
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_to_ipr_with_schwa_deletion() {
        let basic_graph = word_to_ipr("कनक");
        let deleted_graph = word_to_ipr_with_schwa("कनक");

        assert!(deleted_graph.len < basic_graph.len);
        assert_eq!(deleted_graph.nodes[deleted_graph.len - 1].code, [b'K', 0, 0, 0]);
    }

    #[test]
    fn test_nukta_handling() {
        // 'ड़' का टेस्ट - कनवर्टर इसे न्यूक्ता डिटेक्ट करके 'R' कोड असाइन करना चाहिए
        let graph = word_to_ipr("पेड़");
        assert_eq!(graph.nodes[1].code, [b'R', 0, 0, 0]);
    }
}