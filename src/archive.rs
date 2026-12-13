use crate::{config::Config, generator::Generator, models::ArchiveMetadata};
pub fn new_session(config: &Config) -> ArchiveMetadata {
    Generator::random().metadata(config)
}
