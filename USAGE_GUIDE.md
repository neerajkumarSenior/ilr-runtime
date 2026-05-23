# ILR Library Usage Guide (हिंदी में)

## ILR Library को अपने Project में कैसे Use करें

### 1. Dependency जोड़ें

अपने `Cargo.toml` में निम्नलिखित dependencies जोड़ें:

```toml
[dependencies]
ilr-core = { path = "path/to/ilr-runtime/crates/ilr-core" }
ilr-scheduler = { path = "path/to/ilr-runtime/crates/ilr-scheduler" }
```

यदि आप crates.io से install करना चाहते हैं (जब published होगा):

```toml
[dependencies]
ilr-core = "0.1.0"
ilr-scheduler = "0.1.0"
```

---

### 2. Supported Languages (समर्थित भाषाएं)

ILR अब **9 Major Indian Languages** को support करता है:

- **Devanagari**: Hindi, Marathi, Sanskrit, Nepali
- **Bengali**: বাংলা
- **Telugu**: తెలుగు
- **Tamil**: தமிழ்
- **Malayalam**: മലയാളം
- **Kannada**: ಕನ್ನಡ
- **Gujarati**: ગુજરાતી
- **Gurmukhi**: Punjabi (ਪੰਜਾਬੀ)
- **Oriya**: Odia (ଓଡ଼ିଆ)

---

### 3. ILR Core का Use करना

#### Multi-Language Normalization

```rust
use ilr_core::normalize::{
    DevanagariNormalizer, BengaliNormalizer, TeluguNormalizer,
    TamilNormalizer, MalayalamNormalizer, KannadaNormalizer,
    GujaratiNormalizer, GurmukhiNormalizer, OriyaNormalizer
};

fn main() {
    // Hindi (Devanagari)
    let hindi = "भारत एक महान देश है।";
    let normalized = DevanagariNormalizer::normalize_cow(hindi);
    println!("Hindi: {}", normalized);

    // Bengali
    let bengali = "বাংলা এক মহান ভাষা।";
    let normalized = BengaliNormalizer::normalize_cow(bengali);
    println!("Bengali: {}", normalized);

    // Tamil
    let tamil = "தமிழ் ஒரு சிறந்த மொழி.";
    let normalized = TamilNormalizer::normalize_cow(tamil);
    println!("Tamil: {}", normalized);
}
```

#### Word Tokenization (Grapheme Cluster-based)

```rust
use ilr_core::tokenizer::WordTokenizer;
use std::borrow::Cow;

fn main() {
    let hindi_text = "भारत एक महान देश है।";
    let words: Vec<Cow<str>> = WordTokenizer::new(hindi_text).collect();
    
    println!("Words: {:?}", words.iter().map(|s| s.as_ref()).collect::<Vec<_>>());
    // Output: ["भारत", "एक", "महान", "देश", "है"]
}
```

#### Sentence Tokenization

```rust
use ilr_core::tokenizer::SentenceTokenizer;
use std::borrow::Cow;

fn main() {
    let text = "क्या आप आ रहे हैं? हाँ, मैं आ रहा हूँ।";
    let sentences: Vec<Cow<str>> = SentenceTokenizer::new(text).collect();
    
    println!("Sentences: {:?}", sentences.iter().map(|s| s.as_ref()).collect::<Vec<_>>());
    // Output: ["क्या आप आ रहे हैं?", "हाँ, मैं आ रहा हूँ।"]
}
```

#### Phonetic Token (फोनेटिक Token)

```rust
use ilr_core::phonetic::{PhoneticToken, PhoneticFlags, VowelLength};

fn main() {
    // एक phonetic token बनाएं
    let token = PhoneticToken::new(
        0x0905, // 'अ' का Unicode codepoint
        PhoneticFlags::IS_VOWEL,
        VowelLength::Short,
    );
    
    println!("Token: {:?}", token);
}
```

---

### 4. ILR Scheduler का Use करना

#### Simple Pipeline Execution

```rust
use ilr_scheduler::{DagScheduler, TaskNode, OperationType, NodeId};

fn main() {
    let mut scheduler = DagScheduler::new();
    
    // Task 1: Normalize
    let task1 = TaskNode::new(
        1,
        OperationType::Normalize,
        vec![],
        "  भारत  ".to_string(),
        10,
    );
    
    // Task 2: Tokenize (Task 1 पर depend करता है)
    let task2 = TaskNode::new(
        2,
        OperationType::Tokenize,
        vec![NodeId(1)],
        "भारत".to_string(),
        5,
    );
    
    scheduler.add_node(task1);
    scheduler.add_node(task2);
    
    // Pipeline execute करें
    match scheduler.execute() {
        Ok(_) => println!("Success!"),
        Err(e) => println!("Error: {}", e),
    }
}
```

#### Custom Operations

```rust
use ilr_scheduler::{DagScheduler, TaskNode, OperationType, NodeId};

fn main() {
    let mut scheduler = DagScheduler::new();
    
    // Custom operation
    let custom_task = TaskNode::new(
        1,
        OperationType::Custom("my_custom_operation".to_string()),
        vec![],
        "input data".to_string(),
        10,
    );
    
    scheduler.add_node(custom_task);
    scheduler.execute().unwrap();
}
```

---

### 5. Examples Run करें

ILR Core Basic Example:
```bash
cargo run --example usage_example -p ilr-core
```

Multi-Language Example:
```bash
cargo run --example multilanguage_example -p ilr-core
```

ILR Scheduler Example:
```bash
cargo run --example scheduler_example -p ilr-scheduler
```

---

### 6. Key Features

#### ILR Core:
- **Multi-Language Support**: 9 Major Indian Languages
- **Zero-Allocation Normalization**: Cow-based normalization for clean text
- **Grapheme Cluster Tokenization**: Proper Indic script handling
- **Phonetic Tokens**: 8-byte tokens with phonetic features
- **ZWJ/ZWNJ Stripping**: Automatic cleaning of invisible formatting characters
- **Script Agnostic**: All Brahmic scripts supported

#### ILR Scheduler:
- **DAG Execution**: Dependency graph based execution
- **Priority Scheduling**: High priority tasks पहले execute होते हैं
- **Caching**: Results cache होते हैं for performance
- **Cyclic Detection**: Circular dependencies detect होते हैं

---

### 7. Testing

```bash
# All tests run करें
cargo test

# Specific crate के tests run करें
cargo test -p ilr-core
cargo test -p ilr-scheduler

# Specific language normalizer tests
cargo test -p ilr-core normalize::bengali
cargo test -p ilr-core normalize::tamil
```

---

### 8. Performance Tips

1. **Use normalize_cow**: Zero-allocation for clean text
2. **Use references**: `&str` use करें instead of `String` where possible
3. **Reuse schedulers**: Same scheduler instance को reuse करें for caching benefits
4. **Batch operations**: Multiple tasks को एक साथ add करें
5. **Set priorities wisely**: High priority केवल important tasks के लिए use करें

---

### 9. Common Use Cases

#### Multi-Language Text Processing:
```
Input Text (Any Language) → Detect Script → Normalize → Tokenize → Phonetic Analysis → Output
```

#### Transliteration Pipeline:
```
Devanagari Text → Normalize → IPR Conversion → Target Script (Bengali/Tamil/etc.) → Output
```

#### Search/Indexing:
```
Text → Tokenize → Phonetic Normalize → Index (Language-agnostic)
```

#### Cross-Language Search:
```
Hindi Query → Phonetic Normalize → Search in Bengali/Tamil/Telugu corpora
```

---

## सहायता (Help)

अधिक जानकारी के लिए:
- README.md देखें
- Examples देखें (`crates/*/examples/`)
- Tests देखें (`crates/*/src/*.rs` में `#[cfg(test)]` sections)
- Script detection: `ilr_core::script::detect_dominant_script()`
