use crate::config::Config;
use std::{
    collections::HashMap,
    net::IpAddr,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct Limits {
    inner: Arc<Mutex<Inner>>,
    config: Config,
}
struct Inner {
    active: usize,
    ips: HashMap<IpAddr, IpState>,
}
struct IpState {
    active: usize,
    window_started: Instant,
    requests: usize,
}
pub struct Permit {
    limits: Limits,
    ip: IpAddr,
}

impl Limits {
    pub fn new(config: Config) -> Self {
        Self {
            inner: Arc::new(Mutex::new(Inner {
                active: 0,
                ips: HashMap::new(),
            })),
            config,
        }
    }
    pub async fn admit(&self, ip: IpAddr) -> Result<Permit, &'static str> {
        let mut i = self.inner.lock().await;
        let global_full = i.active >= self.config.max_connections;
        let state = i.ips.entry(ip).or_insert(IpState {
            active: 0,
            window_started: Instant::now(),
            requests: 0,
        });
        if state.window_started.elapsed()
            >= Duration::from_secs(self.config.request_rate_window_secs)
        {
            state.window_started = Instant::now();
            state.requests = 0;
        }
        if state.requests >= self.config.request_rate_limit {
            return Err("rate limit");
        }
        let ip_full = state.active >= self.config.max_connections_per_ip;
        if global_full {
            return Err("capacity");
        }
        if ip_full {
            return Err("per-ip capacity");
        }
        state.requests += 1;
        state.active += 1;
        i.active += 1;
        Ok(Permit {
            limits: self.clone(),
            ip,
        })
    }
    pub async fn active(&self) -> usize {
        self.inner.lock().await.active
    }
}
impl Drop for Permit {
    fn drop(&mut self) {
        let limits = self.limits.clone();
        let ip = self.ip;
        tokio::spawn(async move {
            let mut i = limits.inner.lock().await;
            i.active = i.active.saturating_sub(1);
            if let Some(s) = i.ips.get_mut(&ip) {
                s.active = s.active.saturating_sub(1);
            }
        });
    }
}
