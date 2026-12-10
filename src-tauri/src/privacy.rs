use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Mutex;
use url::Url;

/// Core Eitaa DC endpoints (client/download/upload) & Eitaayar Bot API.
pub const ALLOWED_EITAA_HOSTS: &[&str] = &[
    "eitaa.com",
    "eitaa.ir",
    "eitaayar.ir",
];

/// Telemetry, analytics, ad tracking, and Sentry crash hosts observed in web.eitaa.com.
pub const BLOCKED_TELEMETRY_HOSTS: &[&str] = &[
    "etrack.eitaa.com",
    "plausible.eitaa.com",
    "sentry.io",
    "www.googletagmanager.com",
    "googletagmanager.com",
    "www.google-analytics.com",
    "google-analytics.com",
    "firebase.googleapis.com",
    "firebaseinstallations.googleapis.com",
    "fetch.adivery.com",
];

/// Eitaa TL methods that perform crash reporting or ad-impression tracking.
pub const BLOCKED_TL_METHODS: &[&str] = &[
    "crashReport",
    "statAd",
    "statReportAdActionPerformed",
    "adsGetAdsPack",
];

/// TL methods suppressed when Ghost Mode is enabled.
pub const GHOST_SUPPRESSED_METHODS: &[&str] = &[
    "messages.readHistory",
    "channels.readHistory",
    "messages.setTyping",
    "account.updateStatus",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockedEvent {
    pub timestamp: String,
    pub target: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacySnapshot {
    pub blocked_count: u64,
    pub allowed_count: u64,
    pub allowed_hosts: Vec<String>,
    pub blocked_hosts: Vec<String>,
    pub blocked_tl_methods: Vec<String>,
    pub recent_blocks: Vec<BlockedEvent>,
    pub ghost_mode: bool,
    pub strip_fingerprints: bool,
}

pub struct PrivacyFirewall {
    blocked_count: Mutex<u64>,
    allowed_count: Mutex<u64>,
    recent_blocks: Mutex<VecDeque<BlockedEvent>>,
    ghost_mode: Mutex<bool>,
    strip_fingerprints: Mutex<bool>,
}

impl Default for PrivacyFirewall {
    fn default() -> Self {
        Self::new()
    }
}

impl PrivacyFirewall {
    pub fn new() -> Self {
        Self {
            blocked_count: Mutex::new(0),
            allowed_count: Mutex::new(0),
            recent_blocks: Mutex::new(VecDeque::with_capacity(40)),
            ghost_mode: Mutex::new(true),
            strip_fingerprints: Mutex::new(true),
        }
    }

    pub fn set_ghost_mode(&self, enabled: bool) {
        if let Ok(mut g) = self.ghost_mode.lock() {
            *g = enabled;
        }
    }

    pub fn is_ghost_mode(&self) -> bool {
        self.ghost_mode.lock().map(|g| *g).unwrap_or(true)
    }

    pub fn set_strip_fingerprints(&self, enabled: bool) {
        if let Ok(mut s) = self.strip_fingerprints.lock() {
            *s = enabled;
        }
    }

    pub fn is_strip_fingerprints(&self) -> bool {
        self.strip_fingerprints.lock().map(|s| *s).unwrap_or(true)
    }

    fn record_block(&self, target: &str, reason: &str) {
        if let Ok(mut c) = self.blocked_count.lock() {
            *c += 1;
        }
        if let Ok(mut q) = self.recent_blocks.lock() {
            if q.len() >= 40 {
                q.pop_back();
            }
            q.push_front(BlockedEvent {
                timestamp: Utc::now().format("%H:%M:%S").to_string(),
                target: target.to_string(),
                reason: reason.to_string(),
            });
        }
    }

    fn record_allow(&self) {
        if let Ok(mut c) = self.allowed_count.lock() {
            *c += 1;
        }
    }

    pub fn check_url(&self, raw_url: &str) -> Result<Url, String> {
        let parsed = Url::parse(raw_url).map_err(|e| format!("Invalid URL: {e}"))?;
        if parsed.scheme() != "https" {
            self.record_block(raw_url, "Insecure non-HTTPS scheme blocked");
            return Err("Blocked non-HTTPS URL".to_string());
        }

        let host = parsed
            .host_str()
            .ok_or_else(|| "URL missing host".to_string())?
            .to_ascii_lowercase();

        // Check telemetry blocklist BEFORE general allowlist so etrack.eitaa.com / plausible.eitaa.com are always blocked!
        if is_host_in_list(&host, BLOCKED_TELEMETRY_HOSTS) {
            self.record_block(&host, "Eitaa telemetry / Sentry / Plausible blocked");
            return Err(format!("PrivacyFirewall blocked telemetry host: {host}"));
        }

        if !is_host_in_list(&host, ALLOWED_EITAA_HOSTS) {
            self.record_block(&host, "Host not on Eitaa allowlist");
            return Err(format!(
                "PrivacyFirewall blocked non-allowlisted host: {host}"
            ));
        }

        self.record_allow();
        Ok(parsed)
    }

    pub fn check_tl_method(&self, method: &str) -> Result<(), String> {
        if BLOCKED_TL_METHODS.contains(&method) {
            self.record_block(method, "Ad/crash telemetry TL RPC blocked");
            return Err(format!("PrivacyFirewall blocked telemetry TL method: {method}"));
        }
        if self.is_ghost_mode() && GHOST_SUPPRESSED_METHODS.contains(&method) {
            self.record_block(method, "Suppressed by Ghost Mode");
            return Err(format!("Ghost Mode suppressed TL method: {method}"));
        }
        Ok(())
    }

    pub fn record_telemetry_probe(&self, target: &str, reason: &str) {
        self.record_block(target, reason);
    }

    pub fn snapshot(&self) -> PrivacySnapshot {
        PrivacySnapshot {
            blocked_count: self.blocked_count.lock().map(|c| *c).unwrap_or(0),
            allowed_count: self.allowed_count.lock().map(|c| *c).unwrap_or(0),
            allowed_hosts: ALLOWED_EITAA_HOSTS.iter().map(|s| s.to_string()).collect(),
            blocked_hosts: BLOCKED_TELEMETRY_HOSTS
                .iter()
                .map(|s| s.to_string())
                .collect(),
            blocked_tl_methods: BLOCKED_TL_METHODS
                .iter()
                .map(|s| s.to_string())
                .collect(),
            recent_blocks: self
                .recent_blocks
                .lock()
                .map(|q| q.iter().cloned().collect())
                .unwrap_or_default(),
            ghost_mode: self.is_ghost_mode(),
            strip_fingerprints: self.is_strip_fingerprints(),
        }
    }
}

fn is_host_in_list(host: &str, list: &[&str]) -> bool {
    list.iter().any(|entry| {
        let e = entry.to_ascii_lowercase();
        host == e || host.ends_with(&format!(".{e}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_eitaa_subdomains_used_for_telemetry() {
        let fw = PrivacyFirewall::new();
        assert!(fw.check_url("https://armita.eitaa.com/eitaa/").is_ok());
        assert!(fw.check_url("https://etrack.eitaa.com/1").is_err());
        assert!(fw.check_url("https://plausible.eitaa.com/js/pa.js").is_err());
        assert!(fw.check_tl_method("crashReport").is_err());
        assert!(fw.check_tl_method("statAd").is_err());
        assert!(fw.check_tl_method("auth.sendCode").is_ok());
    }
}
