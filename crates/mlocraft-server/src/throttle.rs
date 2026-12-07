//! Per-username limit on failed logins.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Locks a username out after `max_failures` failed logins within `window`.
///
/// The lockout lasts until `window` has passed since the first counted
/// failure; a successful login clears the count. State is in memory, so a
/// restart resets it.
pub struct LoginThrottle {
    max_failures: u32,
    window: Duration,
    failures: Mutex<HashMap<String, Failures>>,
}

struct Failures {
    count: u32,
    first_at: Instant,
}

impl LoginThrottle {
    pub fn new(max_failures: u32, window: Duration) -> Self {
        Self {
            max_failures: max_failures.max(1),
            window,
            failures: Mutex::new(HashMap::new()),
        }
    }

    /// Returns how long to wait if `username` is currently locked out.
    pub fn retry_after(&self, username: &str) -> Option<Duration> {
        self.retry_after_at(username, Instant::now())
    }

    pub fn record_failure(&self, username: &str) {
        self.record_failure_at(username, Instant::now());
    }

    pub fn reset(&self, username: &str) {
        self.lock().remove(username);
    }

    fn retry_after_at(&self, username: &str, now: Instant) -> Option<Duration> {
        let failures = self.lock();
        let entry = failures.get(username)?;
        let elapsed = now.saturating_duration_since(entry.first_at);
        (entry.count >= self.max_failures && elapsed < self.window).then(|| self.window - elapsed)
    }

    fn record_failure_at(&self, username: &str, now: Instant) {
        let mut failures = self.lock();
        // Drop expired entries so unknown usernames cannot grow the map forever.
        failures.retain(|_, f| now.saturating_duration_since(f.first_at) < self.window);
        let entry = failures.entry(username.to_owned()).or_insert(Failures {
            count: 0,
            first_at: now,
        });
        entry.count += 1;
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Failures>> {
        // The map stays consistent even if a holder panicked.
        self.failures
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Duration = Duration::from_secs(900);

    #[test]
    fn locks_after_max_failures_until_the_window_passes() {
        let throttle = LoginThrottle::new(3, WINDOW);
        let start = Instant::now();
        for _ in 0..2 {
            throttle.record_failure_at("alice", start);
        }
        assert_eq!(throttle.retry_after_at("alice", start), None);

        throttle.record_failure_at("alice", start);
        let later = start + Duration::from_secs(100);
        assert_eq!(
            throttle.retry_after_at("alice", later),
            Some(Duration::from_secs(800))
        );
        assert_eq!(throttle.retry_after_at("bob", later), None);
        assert_eq!(throttle.retry_after_at("alice", start + WINDOW), None);
    }

    #[test]
    fn success_resets_and_expired_entries_are_dropped() {
        let throttle = LoginThrottle::new(1, WINDOW);
        let start = Instant::now();
        throttle.record_failure_at("alice", start);
        assert!(throttle.retry_after_at("alice", start).is_some());
        throttle.reset("alice");
        assert_eq!(throttle.retry_after_at("alice", start), None);

        throttle.record_failure_at("ghost", start);
        throttle.record_failure_at("alice", start + WINDOW);
        assert!(!throttle.lock().contains_key("ghost"));
    }
}
