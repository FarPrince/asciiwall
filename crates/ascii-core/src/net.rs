// The one HTTP client setup: every download has timeouts, so a stalled server cannot hang a worker for good.
use std::time::Duration;

pub fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        // between two reads, not for the whole download (the model is 170 MB)
        .timeout_read(Duration::from_secs(30))
        .timeout_write(Duration::from_secs(30))
        .build()
}
