use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct Announcer {
    repeat: Duration,
    text: String,
    at: Option<Instant>,
    serial: u64,
}

impl Announcer {
    pub const REPEAT_MS: u64 = 1500;

    pub fn new() -> Self {
        Self::with_repeat(Duration::from_millis(Self::REPEAT_MS))
    }

    pub fn with_repeat(repeat: Duration) -> Self {
        Self {
            repeat,
            text: String::new(),
            at: None,
            serial: 0,
        }
    }

    pub fn announce(&mut self, text: &str) -> bool {
        self.announce_at(text, Instant::now())
    }

    pub fn announce_at(&mut self, text: &str, now: Instant) -> bool {
        if text.trim().is_empty() {
            return false;
        }
        let repeated = self
            .at
            .is_some_and(|at| text == self.text && now.saturating_duration_since(at) < self.repeat);
        if repeated {
            return false;
        }
        self.text.clear();
        self.text.push_str(text);
        self.at = Some(now);
        self.serial += 1;
        true
    }

    pub fn current(&self) -> Option<&str> {
        self.at.map(|_| self.text.as_str())
    }

    pub fn serial(&self) -> u64 {
        self.serial
    }

    pub fn repeat(&self) -> Duration {
        self.repeat
    }
}

impl Default for Announcer {
    fn default() -> Self {
        Self::new()
    }
}
