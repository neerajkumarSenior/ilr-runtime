// Integration tests for complete ILR workflows

use ilr_core::normalize::DevanagariNormalizer;
use ilr_core::tokenizer::{WordTokenizer, SentenceTokenizer};
use std::borrow::Cow;

#[test]
fn test_complete_normalization_tokenization_pipeline() {
    let input = "  भारत  एक  महान  देश  है।  ";
    
    // Step 1: Normalize
    let normalized = DevanagariNormalizer::normalize_cow(input);
    assert!(matches!(normalized, Cow::Borrowed(_)));
    
    // Step 2: Tokenize
    let words: Vec<Cow<str>> = WordTokenizer::new(&normalized).collect();
    
    // Verify results
    assert_eq!(words.len(), 5);
    assert_eq!(words[0].as_ref(), "भारत");
    assert_eq!(words[1].as_ref(), "एक");
    assert_eq!(words[2].as_ref(), "महान");
    assert_eq!(words[3].as_ref(), "देश");
    assert_eq!(words[4].as_ref(), "है");
}

#[test]
fn test_pipeline_with_dirty_text() {
    let input = "भा\u{200D}रत एक महा\u{200C}न देश है।";
    
    // Step 1: Normalize (should clean ZWJ/ZWNJ)
    let normalized = DevanagariNormalizer::normalize_cow(input);
    assert!(matches!(normalized, Cow::Owned(_)));
    assert_eq!(normalized, "भारत एक महान देश है।");
    
    // Step 2: Tokenize
    let words: Vec<Cow<str>> = WordTokenizer::new(&normalized).collect();
    assert_eq!(words.len(), 5);
}

#[test]
fn test_multisentence_pipeline() {
    let input = "भारत एक महान देश है। यह एक बड़ा देश है।";
    
    // Normalize
    let normalized = DevanagariNormalizer::normalize_cow(input);
    
    // Sentence tokenize
    let sentences: Vec<Cow<str>> = SentenceTokenizer::new(&normalized).collect();
    assert_eq!(sentences.len(), 2);
    
    // Word tokenize each sentence
    for sentence in &sentences {
        let words: Vec<Cow<str>> = WordTokenizer::new(sentence).collect();
        assert!(words.len() >= 4); // Each sentence should have at least 4 words
    }
}

#[test]
fn test_empty_pipeline() {
    let input = "";
    
    // Normalize
    let normalized = DevanagariNormalizer::normalize_cow(input);
    assert_eq!(normalized, "");
    
    // Tokenize
    let words: Vec<Cow<str>> = WordTokenizer::new(&normalized).collect();
    assert_eq!(words.len(), 0);
}

#[test]
fn test_large_text_pipeline() {
    let input = "भारत ".repeat(1000);
    
    // Normalize
    let normalized = DevanagariNormalizer::normalize_cow(&input);
    assert!(matches!(normalized, Cow::Borrowed(_)));
    
    // Tokenize
    let words: Vec<Cow<str>> = WordTokenizer::new(&normalized).collect();
    assert_eq!(words.len(), 1000);
}

#[test]
fn test_mixed_script_pipeline() {
    let input = "Hello विश्व World भारत";
    
    // Normalize
    let normalized = DevanagariNormalizer::normalize_cow(input);
    
    // Tokenize
    let words: Vec<Cow<str>> = WordTokenizer::new(&normalized).collect();
    assert_eq!(words.len(), 4);
}

#[test]
fn test_pipeline_with_punctuation() {
    let input = "भारत, एक महान देश; है!";
    
    // Normalize
    let normalized = DevanagariNormalizer::normalize_cow(input);
    
    // Tokenize
    let words: Vec<Cow<str>> = WordTokenizer::new(&normalized).collect();
    assert_eq!(words.len(), 5); // Words without punctuation
}

#[test]
fn test_real_world_text_pipeline() {
    let input = "भारत गणतंत्र के रूप में 1950 में स्थापित हुआ था। इसकी राजधानी नई दिल्ली है।";
    
    // Normalize
    let normalized = DevanagariNormalizer::normalize_cow(input);
    
    // Sentence tokenize
    let sentences: Vec<Cow<str>> = SentenceTokenizer::new(&normalized).collect();
    assert_eq!(sentences.len(), 2);
    
    // Word tokenize first sentence
    let words: Vec<Cow<str>> = WordTokenizer::new(&sentences[0]).collect();
    assert!(words.len() >= 8);
}
