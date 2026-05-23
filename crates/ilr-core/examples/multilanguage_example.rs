// Multi-Language ILR Example
// यह example सभी Indian languages को demonstrate करता है

use ilr_core::normalize::{
    DevanagariNormalizer, BengaliNormalizer, TeluguNormalizer, 
    MalayalamNormalizer, KannadaNormalizer, GujaratiNormalizer,
    GurmukhiNormalizer, OriyaNormalizer, TamilNormalizer
};

fn main() {
    println!("=== ILR Multi-Language Support ===\n");

    // 1. Hindi (Devanagari)
    println!("1. Hindi (Devanagari):");
    let hindi = "भारत एक महान देश है।";
    let normalized = DevanagariNormalizer::normalize_cow(hindi);
    println!("   Original: {}", hindi);
    println!("   Normalized: {}", normalized);
    println!("   Allocated: {}", matches!(normalized, std::borrow::Cow::Owned(_)));
    println!();

    // 2. Bengali
    println!("2. Bengali:");
    let bengali = "বাংলা এক মহান ভাষা।";
    let normalized = BengaliNormalizer::normalize_cow(bengali);
    println!("   Original: {}", bengali);
    println!("   Normalized: {}", normalized);
    println!("   Allocated: {}", matches!(normalized, std::borrow::Cow::Owned(_)));
    println!();

    // 3. Telugu
    println!("3. Telugu:");
    let telugu = "తెలుగు ఒక గొప్ప భాష.";
    let normalized = TeluguNormalizer::normalize_cow(telugu);
    println!("   Original: {}", telugu);
    println!("   Normalized: {}", normalized);
    println!("   Allocated: {}", matches!(normalized, std::borrow::Cow::Owned(_)));
    println!();

    // 4. Tamil
    println!("4. Tamil:");
    let tamil = "தமிழ் ஒரு சிறந்த மொழி.";
    let normalized = TamilNormalizer::normalize_cow(tamil);
    println!("   Original: {}", tamil);
    println!("   Normalized: {}", normalized);
    println!("   Allocated: {}", matches!(normalized, std::borrow::Cow::Owned(_)));
    println!();

    // 5. Malayalam
    println!("5. Malayalam:");
    let malayalam = "മലയാളം ഒരു മഹത്തരമായ ഭാഷ.";
    let normalized = MalayalamNormalizer::normalize_cow(malayalam);
    println!("   Original: {}", malayalam);
    println!("   Normalized: {}", normalized);
    println!("   Allocated: {}", matches!(normalized, std::borrow::Cow::Owned(_)));
    println!();

    // 6. Kannada
    println!("6. Kannada:");
    let kannada = "ಕನ್ನಡ ಒಂದು ಶ್ರೇಷ್ಠ ಭಾಷೆ.";
    let normalized = KannadaNormalizer::normalize_cow(kannada);
    println!("   Original: {}", kannada);
    println!("   Normalized: {}", normalized);
    println!("   Allocated: {}", matches!(normalized, std::borrow::Cow::Owned(_)));
    println!();

    // 7. Gujarati
    println!("7. Gujarati:");
    let gujarati = "ગુજરાતી એક મહાન ભાષા છે.";
    let normalized = GujaratiNormalizer::normalize_cow(gujarati);
    println!("   Original: {}", gujarati);
    println!("   Normalized: {}", normalized);
    println!("   Allocated: {}", matches!(normalized, std::borrow::Cow::Owned(_)));
    println!();

    // 8. Punjabi (Gurmukhi)
    println!("8. Punjabi (Gurmukhi):");
    let punjabi = "ਪੰਜਾਬੀ ਇੱਕ ਮਹਾਨ ਭਾਸ਼ਾ ਹੈ.";
    let normalized = GurmukhiNormalizer::normalize_cow(punjabi);
    println!("   Original: {}", punjabi);
    println!("   Normalized: {}", normalized);
    println!("   Allocated: {}", matches!(normalized, std::borrow::Cow::Owned(_)));
    println!();

    // 9. Odia (Oriya)
    println!("9. Odia (Oriya):");
    let odia = "ଓଡ଼ିଆ ଏକ ମହାନ ଭାଷା.";
    let normalized = OriyaNormalizer::normalize_cow(odia);
    println!("   Original: {}", odia);
    println!("   Normalized: {}", normalized);
    println!("   Allocated: {}", matches!(normalized, std::borrow::Cow::Owned(_)));
    println!();

    println!("=== All Languages Supported ===");
    println!("✓ Devanagari (Hindi, Marathi, Sanskrit, Nepali)");
    println!("✓ Bengali");
    println!("✓ Telugu");
    println!("✓ Tamil");
    println!("✓ Malayalam");
    println!("✓ Kannada");
    println!("✓ Gujarati");
    println!("✓ Gurmukhi (Punjabi)");
    println!("✓ Oriya (Odia)");
}
