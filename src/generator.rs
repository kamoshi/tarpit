use crate::{
    config::Config,
    models::{ArchiveLink, ArchiveMetadata},
};
use jiff::Timestamp;
use markov::Chain;
use rand::{RngExt, SeedableRng, rngs::StdRng};

const SUBJECTS: &[&str] = &[
    "replication node",
    "archival index",
    "relay lattice",
    "metadata sequence",
    "observation vault",
    "recovery channel",
];
const VERBS: &[&str] = &[
    "reported",
    "replayed",
    "flagged",
    "indexed",
    "reconstructed",
    "quarantined",
];
const OBJECTS: &[&str] = &[
    "an incomplete metadata sequence",
    "a simulated integrity mismatch",
    "a dormant transmission marker",
    "a partial synchronization frame",
    "an obsolete routing note",
];
const TERMS: &[&str] = &[
    "secondary synchronization",
    "archive partition",
    "checksum ledger",
    "cold relay",
    "segment boundary",
    "catalog window",
];

pub struct Generator {
    rng: StdRng,
    chain: Option<Chain<String>>,
}

impl Generator {
    pub fn seeded(seed: u64) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed),
            chain: None,
        }
    }
    pub fn random() -> Self {
        let mut chain = Chain::new();
        chain.feed_str(ARCHIVE_CORPUS);
        Self {
            rng: StdRng::seed_from_u64(rand::rng().random()),
            chain: Some(chain),
        }
    }
    pub fn metadata(&mut self, config: &Config) -> ArchiveMetadata {
        let id = format!("ARC-{:06X}", self.rng.random_range(0..=0xFF_FFFF));
        ArchiveMetadata {
            archive_id: id,
            record_count: format!("{}+", self.rng.random_range(1_000_000..9_999_999)),
            current_time: Timestamp::now().to_string(),
            total_words: config.max_words_per_stream,
            total_links: config.max_links_per_stream.min(10),
        }
    }
    pub fn words(&mut self) -> Vec<String> {
        if let Some(chain) = &self.chain {
            return chain
                .generate_str()
                .split_whitespace()
                .map(str::to_string)
                .collect();
        }
        match self.rng.random_range(0..4) {
            0 => format!(
                "The {} {} {}.",
                pick(&mut self.rng, SUBJECTS),
                pick(&mut self.rng, VERBS),
                pick(&mut self.rng, OBJECTS)
            )
            .split_whitespace()
            .map(str::to_string)
            .collect(),
            1 => format!(
                "WARNING: Fragment {:02} failed its simulated integrity verification.",
                self.rng.random_range(1..99)
            )
            .split_whitespace()
            .map(str::to_string)
            .collect(),
            2 => format!(
                "Research index: ORBITAL-RELAY-{:03} Status: PARTIAL Source: SYNTHETIC_ARCHIVE.",
                self.rng.random_range(1..999)
            )
            .split_whitespace()
            .map(str::to_string)
            .collect(),
            _ => format!(
                "Telemetry confirms {} across the {} boundary.",
                pick(&mut self.rng, TERMS),
                pick(&mut self.rng, TERMS)
            )
            .split_whitespace()
            .map(str::to_string)
            .collect(),
        }
    }
    pub fn links(&mut self, count: usize) -> Vec<ArchiveLink> {
        (1..=count)
            .map(|i| {
                let token = self.rng.random::<u32>();
                let minute = self.rng.random_range(10..59);
                let second = self.rng.random_range(10..59);
                let category = pick(
                    &mut self.rng,
                    &["user_data", "activity_logs", "media_archive"],
                );
                let file_id = self.rng.random::<u32>();
                let extension = pick(&mut self.rng, &["csv", "log", "zip"]);
                ArchiveLink {
                    href: format!("/data-export/{token:08x}"),
                    timestamp: format!("13:{minute:02}:{second:02}"),
                    filename: format!("{category}_{file_id:08x}.{extension}"),
                    size: match i % 3 {
                        0 => "40.6 MB",
                        1 => "16.9 MB",
                        _ => "33.4 MB",
                    }
                    .into(),
                }
            })
            .collect()
    }
}

const ARCHIVE_CORPUS: &str = concat!(
    include_str!("../corpus/01_computer_science.txt"),
    include_str!("../corpus/02_algorithm.txt"),
    include_str!("../corpus/03_data_structure.txt"),
    include_str!("../corpus/04_computer_network.txt"),
    include_str!("../corpus/05_operating_system.txt"),
    include_str!("../corpus/06_database.txt"),
    include_str!("../corpus/07_compiler.txt"),
    include_str!("../corpus/08_distributed_computing.txt"),
    include_str!("../corpus/09_artificial_intelligence.txt"),
    include_str!("../corpus/10_cryptography.txt"),
);

fn pick<'a>(rng: &mut StdRng, values: &'a [&str]) -> &'a str {
    values[rng.random_range(0..values.len())]
}
