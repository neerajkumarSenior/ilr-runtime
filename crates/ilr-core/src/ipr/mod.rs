pub mod types;
pub mod schwa;
pub mod distance;
pub mod g2p;

pub use types::{PhonemeClass, PhonemeNode, PhonemeGraph};
pub use schwa::{is_schwa, is_consonant, delete_node, apply_schwa_deletion};
pub use distance::phonetic_distance;
pub use g2p::{word_to_ipr, word_to_ipr_with_schwa};
