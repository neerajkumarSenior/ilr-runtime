use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use ilr_core::normalize::DevanagariNormalizer;
use ilr_core::tokenizer::{WordTokenizer, SentenceTokenizer};

fn bench_normalization_clean_text(c: &mut Criterion) {
    let text = "भारत एक महान देश है।";
    c.bench_function("normalize_clean_text", |b| {
        b.iter(|| DevanagariNormalizer::normalize_cow(black_box(text)))
    });
}

fn bench_normalization_dirty_text(c: &mut Criterion) {
    let text = "भा\u{200D}रत एक महा\u{200C}न देश है।";
    c.bench_function("normalize_dirty_text", |b| {
        b.iter(|| DevanagariNormalizer::normalize_cow(black_box(text)))
    });
}

fn bench_normalization_long_text(c: &mut Criterion) {
    let text = "भारत एक महान देश है।".repeat(100);
    c.bench_function("normalize_long_text", |b| {
        b.iter(|| DevanagariNormalizer::normalize_cow(black_box(&text)))
    });
}

fn bench_word_tokenization_short(c: &mut Criterion) {
    let text = "भारत एक महान देश है।";
    c.bench_function("word_tokenize_short", |b| {
        b.iter(|| {
            let tokenizer = WordTokenizer::new(black_box(text));
            tokenizer.collect::<Vec<_>>()
        })
    });
}

fn bench_word_tokenization_long(c: &mut Criterion) {
    let text = "भारत एक महान देश है। ".repeat(100);
    c.bench_function("word_tokenize_long", |b| {
        b.iter(|| {
            let tokenizer = WordTokenizer::new(black_box(&text));
            tokenizer.collect::<Vec<_>>()
        })
    });
}

fn bench_sentence_tokenization(c: &mut Criterion) {
    let text = "क्या आप आ रहे हैं? हाँ, मैं आ रहा हूँ। यह बहुत अच्छा है!";
    c.bench_function("sentence_tokenize", |b| {
        b.iter(|| {
            let tokenizer = SentenceTokenizer::new(black_box(text));
            tokenizer.collect::<Vec<_>>()
        })
    });
}

fn bench_normalization_sizes(c: &mut Criterion) {
    let mut group = c.benchmark_group("normalization_sizes");
    for size in [10, 100, 1000, 10000].iter() {
        let text = "भारत ".repeat(*size);
        group.bench_with_input(BenchmarkId::new("text", size), size, |b, _| {
            b.iter(|| DevanagariNormalizer::normalize_cow(black_box(&text)))
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_normalization_clean_text,
    bench_normalization_dirty_text,
    bench_normalization_long_text,
    bench_word_tokenization_short,
    bench_word_tokenization_long,
    bench_sentence_tokenization,
    bench_normalization_sizes
);
criterion_main!(benches);
