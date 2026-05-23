# Indic Language Runtime (ILR)

A high-performance, modular system for Indian language processing written in Rust.

## Features
- **Zero-copy design**: Stack-allocated grapheme processing and phonetic tokenization.
- **Intermediate Phonetic Representation (IPR)**: Phoneme-first transliteration and acoustic fuziness mapping.
- **DAG Execution Engine**: Multi-core pipeline execution scheduler with dependency caching.
- **Script Agnostic Core**: Modular script schemas (Devanagari, Tamil, Bengali, Telugu, etc.) mapping to an internal Sound DNA representation.
