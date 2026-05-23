pub mod unicode;
pub mod detector;

pub use unicode::IndicScript;
pub use detector::{detect_dominant_script, detect_language};
