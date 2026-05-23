// ILR Core Usage Example
// यह example दिखाता है कि ILR Core library को कैसे use करें

use ilr_core::tokenizer::{WordTokenizer, SentenceTokenizer};
use ilr_core::normalize::DevanagariNormalizer;

fn main() {
    println!("=== ILR Core Library Usage Example ===\n");

    // 1. Normalization Example (Zero-Allocation)
    println!("1. Devanagari Normalization (Zero-Allocation):");
    let clean_text = "भारत एक महान देश है।";
    let normalized = DevanagariNormalizer::normalize_cow(clean_text);
    println!("   Text: {}", clean_text);
    println!("   Normalized: {}", normalized);
    println!("   Memory allocated: {}", matches!(normalized, std::borrow::Cow::Owned(_)));
    println!();

    // 2. ZWJ/ZWNJ Stripping Example
    println!("2. ZWJ/ZWNJ Stripping:");
    let dirty_text = "द\u{200D}ेश"; // Contains invisible ZWJ character
    let cleaned = DevanagariNormalizer::normalize_cow(dirty_text);
    println!("   Dirty text: \"द\\u{{200D}}ेश\"");
    println!("   Cleaned: {}", cleaned);
    println!();

    // 3. Word Tokenization Example (with normalization)
    println!("3. Word Tokenization (with normalization):");
    let hindi_text = "भारत एक महान देश है।";
    let normalized_text = DevanagariNormalizer::normalize_cow(hindi_text);
    let words: Vec<std::borrow::Cow<str>> = WordTokenizer::new(&normalized_text).collect();
    println!("   Text: {}", hindi_text);
    println!("   Words: {:?}", words.iter().map(|s| s.as_ref()).collect::<Vec<_>>());
    println!();

    // 4. Sentence Tokenization Example
    println!("4. Sentence Tokenization:");
    let sentences_text = "क्या आप आ रहे हैं? हाँ, मैं आ रहा हूँ।";
    let sentences: Vec<std::borrow::Cow<str>> = SentenceTokenizer::new(sentences_text).collect();
    println!("   Text: {}", sentences_text);
    println!("   Sentences: {:?}", sentences.iter().map(|s| s.as_ref()).collect::<Vec<_>>());
    println!();

    // 5. Phonetic Token Structure Information
    println!("5. Phonetic Token Structure:");
    println!("   PhoneticToken is the atomic block of ILR:");
    println!("   - Size: 8 bytes (zero heap allocation)");
    println!("   - Contains: codepoint, flags, vowel_length");
    println!("   - Flags include: VOICED, ASPIRATED, NASALIZED, RETROFLEX, etc.");
    println!();

    println!("=== Example Complete ===");
}
