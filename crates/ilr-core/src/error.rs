//! Error types for ILR Core operations
use thiserror::Error;

/// Errors that can occur during text normalization
#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum NormalizationError {
    #[error("Invalid UTF-8 sequence in input text")]
    InvalidUtf8,
    
    #[error("Input text is too large: {0} bytes (max: {1})")]
    InputTooLarge(usize, usize),
    
    #[error("Unsupported script: {0}")]
    UnsupportedScript(String),
    
    #[error("Normalization failed: {0}")]
    NormalizationFailed(String),
}

/// Errors that can occur during tokenization
#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum TokenizationError {
    #[error("Empty input text")]
    EmptyInput,
    
    #[error("Invalid grapheme cluster at position {0}")]
    InvalidGraphemeCluster(usize),
    
    #[error("Tokenization failed: {0}")]
    TokenizationFailed(String),
    
    #[error("Input contains only whitespace/punctuation")]
    OnlySeparators,
}

/// Errors that can occur during script detection
#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum ScriptDetectionError {
    #[error("Cannot detect script from empty input")]
    EmptyInput,
    
    #[error("Mixed scripts detected: {0:?}")]
    MixedScripts(Vec<String>),
    
    #[error("Unknown script")]
    UnknownScript,
}

/// Result type for normalization operations
pub type NormalizationResult<T> = Result<T, NormalizationError>;

/// Result type for tokenization operations
pub type TokenizationResult<T> = Result<T, TokenizationError>;

/// Result type for script detection operations
pub type ScriptDetectionResult<T> = Result<T, ScriptDetectionError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = NormalizationError::InvalidUtf8;
        assert_eq!(err.to_string(), "Invalid UTF-8 sequence in input text");
    }

    #[test]
    fn test_error_clone() {
        let err1 = TokenizationError::EmptyInput;
        let err2 = err1.clone();
        assert_eq!(err1, err2);
    }

    #[test]
    fn test_error_equality() {
        let err1 = NormalizationError::UnsupportedScript("Test".to_string());
        let err2 = NormalizationError::UnsupportedScript("Test".to_string());
        assert_eq!(err1, err2);
    }
}
