use unicode_segmentation::UnicodeSegmentation;

/// Zero-copy grapheme cluster iterator for Indic text.
/// Uses `unicode-segmentation` to preserve combined forms like क्ष, त्र, and conjuncts.
pub struct GraphemeClusters<'a> {
    iter: unicode_segmentation::Graphemes<'a>,
}

impl<'a> GraphemeClusters<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { iter: text.graphemes(true) }
    }
}

impl<'a> Iterator for GraphemeClusters<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grapheme_clusters_basic() {
        let text = "भारत";
        let graphemes: Vec<&str> = GraphemeClusters::new(text).collect();
        assert_eq!(graphemes, vec!["भा", "र", "त"]);
    }

    #[test]
    fn test_grapheme_clusters_conjunct() {
        let text = "क्ष";
        let graphemes: Vec<&str> = GraphemeClusters::new(text).collect();
        assert_eq!(graphemes, vec!["क्ष"]);
    }
}
