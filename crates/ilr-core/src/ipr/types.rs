/// भारतीय ध्वनियों का वैज्ञानिक वर्गीकरण
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhonemeClass {
    Vowel,       // स्वर (e.g., A, AA, I, II)
    Consonant,   // व्यंजन (e.g., K, KH, G, GH)
    Nasal,       // अनुस्वार / पंचमाक्षर (e.g., N, M)
    Fricative,   // ऊष्म वर्ण (e.g., SH, S, H)
    Modifier,    // नुक्ता या अन्य ध्वनि परिवर्तन मार्क
}

/// एक सिंगल ध्वनि इकाई (Phoneme Node)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhonemeNode {
    pub code: [u8; 4],        // 4-बाइट कॉम्पैक्ट साउंड सिग्नेचर (e.g., b"K\0\0\0")
    pub class: PhonemeClass,  // ध्वनि का प्रकार
    pub weight: u8,           // फ़ज़ी मैचिंग के लिए एकूस्टिक वेट (Acoustic Weight)
}

impl PhonemeNode {
    /// नया नोड बनाने के लिए हेल्पर कंस्ट्रक्टर
    pub fn new(code_str: &str, class: PhonemeClass, weight: u8) -> Self {
        let mut code = [0u8; 4];
        let bytes = code_str.as_bytes();
        let len = bytes.len().min(4);
        code[..len].copy_from_slice(&bytes[..len]);
        
        Self { code, class, weight }
    }
}

/// Directed Acyclic Sound Graph (DAG) का स्टैक-एलोकेटेड ढांचा (0-Allocation)
#[derive(Debug, Clone, Copy)]
pub struct PhonemeGraph<'a> {
    pub nodes: [PhonemeNode; 64],  // अधिकतम 64 ध्वनि नोड्स प्रति शब्द (Stack Boundary)
    pub edges: [u8; 64],           // अगले नोड का इंडेक्स पॉइंटर (Adjacency Matrix Array)
    pub len: usize,                // ग्राफ में वास्तविक नोड्स की संख्या
    pub original_text: &'a str,    // ऑरिजनल स्ट्रिंग का लाइफटाइम रेफरेंस (Zero-Copy)
}

impl<'a> PhonemeGraph<'a> {
    /// एक खाली फोनेटिक ग्राफ इनिशियलाइज करना
    pub fn new(original_text: &'a str) -> Self {
        Self {
            nodes: [PhonemeNode { code: [0; 4], class: PhonemeClass::Consonant, weight: 0 }; 64],
            edges: [0; 64],
            len: 0,
            original_text,
        }
    }

    /// बिना हीप एलोकेशन के ग्राफ में नया नोड जोड़ना (Stack Safety के साथ)
    pub fn push_node(&mut self, node: PhonemeNode) -> Result<usize, &'static str> {
        if self.len >= 64 {
            return Err("IPR Graph Buffer Overflow: Word exceeds 64 phonemes limit");
        }
        let current_index = self.len;
        self.nodes[current_index] = node;
        
        // डिफ़ॉल्ट रूप से एज को अगले लीनियर इंडेक्स पर सेट करें
        if current_index > 0 {
            self.edges[current_index - 1] = current_index as u8;
        }
        
        self.len += 1;
        Ok(current_index)
    }
}
