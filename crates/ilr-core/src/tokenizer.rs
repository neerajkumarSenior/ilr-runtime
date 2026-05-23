use std::borrow::Cow;
use unicode_segmentation::UnicodeSegmentation;

use crate::script::detect_language;

pub mod grapheme;
pub mod stopwords;
pub use grapheme::GraphemeClusters;
pub use stopwords::is_stopword;
pub use crate::Language;

/// Result of tokenizing text through the ILR pipeline.
pub struct TokenizationResult<'a> {
    pub language: Option<Language>,
    pub tokens: Vec<Cow<'a, str>>,
}

impl<'a> TokenizationResult<'a> {
    #[inline]
    pub fn language(&self) -> Option<Language> {
        self.language
    }
}

/// Word Tokenizer for Indic text using grapheme clusters
pub struct WordTokenizer<'a> {
    cursor: usize,
    graphemes: Vec<&'a str>,
}

impl<'a> WordTokenizer<'a> {
    pub fn new(text: &'a str) -> Self {
        let graphemes: Vec<&str> = GraphemeClusters::new(text).collect();
        Self { 
            cursor: 0,
            graphemes,
        }
    }
}

impl<'a> Iterator for WordTokenizer<'a> {
    type Item = Cow<'a, str>;

    fn next(&mut self) -> Option<Self::Item> {
        let len = self.graphemes.len();
        
        // Skip leading whitespace / punctuation
        while self.cursor < len {
            let c = self.graphemes[self.cursor];
            if is_word_separator(c) {
                self.cursor += 1;
            } else {
                break;
            }
        }
        
        if self.cursor >= len {
            return None;
        }
        
        let start = self.cursor;
        // Read until next separator
        while self.cursor < len {
            let c = self.graphemes[self.cursor];
            if is_word_separator(c) {
                break;
            }
            self.cursor += 1;
        }
        let end = self.cursor;
        
        // If it's a single grapheme, return borrowed (zero-copy)
        if start + 1 == end {
            Some(Cow::Borrowed(self.graphemes[start]))
        } else {
            // Multiple graphemes, need to allocate
            let word: String = self.graphemes[start..end].concat();
            Some(Cow::Owned(word))
        }
    }
}

/// Sentence Tokenizer for Indic text using grapheme clusters
pub struct SentenceTokenizer<'a> {
    cursor: usize,
    graphemes: Vec<&'a str>,
}

impl<'a> SentenceTokenizer<'a> {
    pub fn new(text: &'a str) -> Self {
        let graphemes: Vec<&str> = text.graphemes(true).collect();
        Self { 
            cursor: 0,
            graphemes,
        }
    }
}

impl<'a> Iterator for SentenceTokenizer<'a> {
    type Item = Cow<'a, str>;

    fn next(&mut self) -> Option<Self::Item> {
        let len = self.graphemes.len();
        
        // Skip leading whitespace or sentence separators
        while self.cursor < len {
            let c = self.graphemes[self.cursor];
            if c.chars().next().map(|ch| ch.is_whitespace()).unwrap_or(false) || is_sentence_separator(c) {
                self.cursor += 1;
            } else {
                break;
            }
        }
        
        if self.cursor >= len {
            return None;
        }
        
        let start = self.cursor;
        while self.cursor < len {
            let c = self.graphemes[self.cursor];
            self.cursor += 1;
            if is_sentence_separator(c) {
                break;
            }
        }
        let end = self.cursor;
        
        // If it's a single grapheme, return borrowed (zero-copy)
        if start + 1 == end {
            Some(Cow::Borrowed(self.graphemes[start].trim()))
        } else {
            // Multiple graphemes, need to allocate
            let sentence: String = self.graphemes[start..end].concat();
            Some(Cow::Owned(sentence.trim().to_string()))
        }
    }
}

#[inline]
fn is_word_separator(c: &str) -> bool {
    c.chars().next().map(|ch| ch.is_whitespace()).unwrap_or(false) || ",.?!;:\"'()[]{}<>।॥-\u{200B}".contains(c)
}

#[inline]
fn is_sentence_separator(c: &str) -> bool {
    ".?!।॥".contains(c)
}

/// Tokenize text, detect language, and optionally filter stopwords for known languages.
pub fn tokenize_text<'a>(text: &'a str) -> TokenizationResult<'a> {
    let language = detect_language(text);
    let tokens: Vec<Cow<'a, str>> = WordTokenizer::new(text)
        .filter(|token| match language {
            Some(ref lang) => !is_stopword(token.as_ref(), lang),
            None => true,
        })
        .collect();

    TokenizationResult { language, tokens }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_tokenizer() {
        let text = "भारत एक महान देश है।";
        let words: Vec<Cow<str>> = WordTokenizer::new(text).collect();
        assert_eq!(words.iter().map(|s| s.as_ref()).collect::<Vec<_>>(), vec!["भारत", "एक", "महान", "देश", "है"]);
    }

    #[test]
    fn test_sentence_tokenizer() {
        let text = "क्या आप आ रहे हैं? हाँ, मैं आ रहा हूँ।";
        let sentences: Vec<Cow<str>> = SentenceTokenizer::new(text).collect();
        assert_eq!(sentences.iter().map(|s| s.as_ref()).collect::<Vec<_>>(), vec!["क्या आप आ रहे हैं?", "हाँ, मैं आ रहा हूँ।"]);
    }

    #[test]
    fn test_sentence_empty_string() {
        let text = "";
        let sentences: Vec<Cow<str>> = SentenceTokenizer::new(text).collect();
        assert_eq!(sentences.len(), 0);
    }

    #[test]
    fn test_sentence_only_whitespace() {
        let text = "   \n\t  ";
        let sentences: Vec<Cow<str>> = SentenceTokenizer::new(text).collect();
        assert_eq!(sentences.len(), 0);
    }

    #[test]
    fn test_sentence_no_terminators() {
        let text = "यह एक वाक्य है";
        let sentences: Vec<Cow<str>> = SentenceTokenizer::new(text).collect();
        assert_eq!(sentences.len(), 1);
        assert_eq!(sentences[0].as_ref(), "यह एक वाक्य है");
    }

    #[test]
    fn test_grapheme_clustering() {
        // Test that "देश" is treated as a single word, not split into graphemes
        let text = "देश";
        let words: Vec<Cow<str>> = WordTokenizer::new(text).collect();
        assert_eq!(words.len(), 1);
        assert_eq!(words[0].as_ref(), "देश");
        
        // Verify that the word contains the correct grapheme clusters
        let graphemes: Vec<&str> = text.graphemes(true).collect();
        // "देश" should be 2 graphemes: "द" and "ेश" (or similar depending on Unicode)
        // But the tokenizer should combine them into one word
        assert!(graphemes.len() >= 2, "Should have multiple graphemes");
    }

    #[test]
    fn test_matra_handling() {
        // Test that words with matras are handled correctly
        let text = "है";
        let words: Vec<Cow<str>> = WordTokenizer::new(text).collect();
        assert_eq!(words.len(), 1);
        assert_eq!(words[0].as_ref(), "है");
    }

    #[test]
    fn test_empty_string() {
        let text = "";
        let words: Vec<Cow<str>> = WordTokenizer::new(text).collect();
        assert_eq!(words.len(), 0);
    }

    #[test]
    fn test_only_whitespace() {
        let text = "   \n\t  ";
        let words: Vec<Cow<str>> = WordTokenizer::new(text).collect();
        assert_eq!(words.len(), 0);
    }

    #[test]
    fn test_only_punctuation() {
        let text = "...!!!";
        let words: Vec<Cow<str>> = WordTokenizer::new(text).collect();
        assert_eq!(words.len(), 0);
    }

    #[test]
    fn test_mixed_script() {
        let text = "Hello विश्व World";
        let words: Vec<Cow<str>> = WordTokenizer::new(text).collect();
        assert_eq!(words.len(), 3);
    }

    #[test]
    fn test_long_text() {
        let text = "भारत ".repeat(100);
        let words: Vec<Cow<str>> = WordTokenizer::new(&text).collect();
        assert_eq!(words.len(), 100);
    }

    #[test]
    fn test_tokenize_text_filters_hindi_stopwords() {
        let text = "भारत एक महान देश है";
        let result = tokenize_text(text);
        assert_eq!(result.language, Some(Language::Hindi));
        assert_eq!(result.tokens.iter().map(|s| s.as_ref()).collect::<Vec<_>>(), vec!["भारत", "महान", "देश"]);
    }

    #[test]
    fn test_tokenize_text_preserves_unknown_language() {
        let text = "Hello world";
        let result = tokenize_text(text);
        assert_eq!(result.language, None);
        assert_eq!(result.tokens.iter().map(|s| s.as_ref()).collect::<Vec<_>>(), vec!["Hello", "world"]);
    }
}
