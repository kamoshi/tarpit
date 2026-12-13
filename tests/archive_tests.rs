use archive_tarpit::{config::Config, generator::Generator};

#[test]
fn seeded_generator_is_deterministic_and_synthetic() {
    let c = Config::default();
    let mut a = Generator::seeded(7);
    let mut b = Generator::seeded(7);
    assert_eq!(a.metadata(&c).archive_id, b.metadata(&c).archive_id);
    let text = a.words().join(" ");
    assert!(!text.is_empty());
    assert!(!text.contains('<'));
    assert!(text.is_ascii());
}
