use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

pub enum Redraw {
    Ready,
    Hidden,
    Retry(Instant),
}

impl Redraw {
    // Metal can report occlusion before the window event arrives.
    pub fn retry(now: Instant) -> Self {
        Self::Retry(now + Duration::from_millis(500))
    }

    pub fn ready(&self, now: Instant) -> bool {
        match self {
            Self::Ready => true,
            Self::Hidden => false,
            Self::Retry(at) => now >= *at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queued_redraws_cannot_bypass_backoff() {
        let start = Instant::now();
        let mut state = Redraw::Ready;
        let mut attempts = Vec::new();
        for ms in 0..=1500 {
            let now = start + Duration::from_millis(ms);
            if state.ready(now) {
                attempts.push(ms);
                state = Redraw::retry(now);
            }
        }
        assert_eq!(attempts, [0, 500, 1000, 1500]);
    }

    #[test]
    fn hidden_window_does_not_retry_on_timeout() {
        assert!(!Redraw::Hidden.ready(Instant::now() + Duration::from_secs(60)));
    }
}
