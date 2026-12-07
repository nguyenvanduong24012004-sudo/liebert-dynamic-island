use std::sync::OnceLock;
use std::time::Duration;

static SHARED_AGENT: OnceLock<ureq::Agent> = OnceLock::new();

/// Shared HTTP client (`rustls` trust store initialized once across all workers to save RAM).
pub fn http_agent() -> &'static ureq::Agent {
    SHARED_AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(4)))
            .timeout_global(Some(Duration::from_secs(10)))
            .build()
            .into()
    })
}
