use archive_tarpit::{config::Config, generator::Generator, limits::Limits};
use std::net::{IpAddr, Ipv4Addr};

#[test]
fn identifiers_have_safe_archive_shape() {
    let mut g = Generator::seeded(1);
    let id = g.metadata(&Config::default()).archive_id;
    assert!(id.starts_with("ARC-"));
    assert_eq!(id.len(), 10);
    assert!(id[4..].chars().all(|c| c.is_ascii_hexdigit()));
}

#[tokio::test]
async fn limits_reject_per_ip_and_release_capacity() {
    let mut c = Config::default();
    c.max_connections = 2;
    c.max_connections_per_ip = 1;
    let limits = Limits::new(c);
    let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let first = limits.admit(ip).await.expect("first permit");
    assert!(limits.admit(ip).await.is_err());
    drop(first);
    tokio::task::yield_now().await;
    assert!(limits.admit(ip).await.is_ok());
}
