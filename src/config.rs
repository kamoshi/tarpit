use std::{env, net::SocketAddr, num::ParseIntError};

#[derive(Clone, Debug)]
pub struct Config {
    pub bind_address: String,
    pub max_connections: usize,
    pub max_connections_per_ip: usize,
    pub max_stream_duration_secs: u64,
    pub max_words_per_stream: usize,
    pub word_delay_ms: u64,
    pub max_links_per_stream: usize,
    pub streaming_enabled: bool,
    pub request_rate_limit: usize,
    pub request_rate_window_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind_address: "127.0.0.1:8080".into(),
            max_connections: 32,
            max_connections_per_ip: 4,
            max_stream_duration_secs: 120,
            max_words_per_stream: 500,
            word_delay_ms: 25,
            max_links_per_stream: 10,
            streaming_enabled: true,
            request_rate_limit: 30,
            request_rate_window_secs: 60,
        }
    }
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let d = Self::default();
        let c = Self {
            bind_address: get_string("BIND_ADDRESS", d.bind_address),
            max_connections: get_usize("MAX_CONNECTIONS", d.max_connections)?,
            max_connections_per_ip: get_usize("MAX_CONNECTIONS_PER_IP", d.max_connections_per_ip)?,
            max_stream_duration_secs: get_u64(
                "MAX_STREAM_DURATION_SECS",
                d.max_stream_duration_secs,
            )?,
            max_words_per_stream: get_usize("MAX_WORDS_PER_STREAM", d.max_words_per_stream)?,
            word_delay_ms: get_u64("WORD_DELAY_MS", d.word_delay_ms)?,
            max_links_per_stream: get_usize("MAX_LINKS_PER_STREAM", d.max_links_per_stream)?,
            streaming_enabled: get_bool("STREAMING_ENABLED", d.streaming_enabled)?,
            request_rate_limit: get_usize("REQUEST_RATE_LIMIT", d.request_rate_limit)?,
            request_rate_window_secs: get_u64(
                "REQUEST_RATE_WINDOW_SECS",
                d.request_rate_window_secs,
            )?,
        };
        c.validate()?;
        Ok(c)
    }

    pub fn validate(&self) -> Result<(), String> {
        self.bind_address
            .parse::<SocketAddr>()
            .map_err(|e| format!("BIND_ADDRESS: {e}"))?;
        if self.max_connections == 0
            || self.max_connections_per_ip == 0
            || self.max_connections_per_ip > self.max_connections
        {
            return Err("connection limits must be positive and per-IP <= global".into());
        }
        if self.max_stream_duration_secs == 0
            || self.max_words_per_stream == 0
            || self.max_links_per_stream == 0
        {
            return Err("stream limits must be positive".into());
        }
        if self.request_rate_limit == 0 || self.request_rate_window_secs == 0 {
            return Err("request rate limits must be positive".into());
        }
        Ok(())
    }
}

fn get_string(key: &str, default: String) -> String {
    env::var(key).unwrap_or(default)
}
fn get_usize(key: &str, default: usize) -> Result<usize, String> {
    parse(key, env::var(key).ok().unwrap_or(default.to_string()))
}
fn get_u64(key: &str, default: u64) -> Result<u64, String> {
    parse(key, env::var(key).ok().unwrap_or(default.to_string()))
}
fn parse<T: std::str::FromStr<Err = ParseIntError>>(key: &str, value: String) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("{key} must be an integer"))
}
fn get_bool(key: &str, default: bool) -> Result<bool, String> {
    match env::var(key)
        .ok()
        .unwrap_or(default.to_string())
        .to_ascii_lowercase()
        .as_str()
    {
        "1" | "true" | "yes" | "on" => Ok(true),
        "0" | "false" | "no" | "off" => Ok(false),
        _ => Err(format!("{key} must be a boolean")),
    }
}
