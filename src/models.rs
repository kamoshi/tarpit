use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArchiveMetadata {
    pub archive_id: String,
    pub record_count: String,
    pub current_time: String,
    pub total_words: usize,
    pub total_links: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArchiveLink {
    pub href: String,
    pub timestamp: String,
    pub filename: String,
    pub size: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Progress {
    pub words_sent: usize,
    pub words_total: usize,
    pub percent: u8,
}
