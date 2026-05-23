#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod phonetic;
pub mod script;
pub mod normalize;
pub mod ipr;
pub mod types;
pub use types::Language;

pub mod tokenizer;
pub mod error;

pub use error::{
    NormalizationError, TokenizationError, ScriptDetectionError,
    NormalizationResult, TokenizationResult, ScriptDetectionResult
};
