//! Server settings read from the environment.

use std::time::Duration;

const DAY_SECS: u64 = 24 * 60 * 60;
const MIB: usize = 1024 * 1024;

/// Who may create an account through `POST /api/v1/auth/register`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RegistrationPolicy {
    /// Anyone who can reach the server may register.
    Open,
    /// Registration works only while the server has no accounts, so the
    /// owner can create the first one; afterwards it is closed.
    #[default]
    FirstAccountOnly,
    /// Registration is disabled.
    Closed,
}

impl RegistrationPolicy {
    /// Parses `MLOCRAFT_REGISTRATION`: `open`, `first-account` or `closed`.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "open" => Some(Self::Open),
            "first-account" => Some(Self::FirstAccountOnly),
            "closed" => Some(Self::Closed),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub registration: RegistrationPolicy,
    /// Failed logins for one username before it is locked out.
    pub login_max_failures: u32,
    /// How long failed logins are counted and a lockout lasts.
    pub login_lockout: Duration,
    /// A device token stops working after this long without any request.
    pub token_idle_timeout: Duration,
    /// Largest accepted body of a workspace upload or push. The first upload
    /// sends the whole workspace in one request. Other requests keep axum's
    /// default limit of 2 MiB.
    pub max_body_bytes: usize,
    /// Operations kept per workspace for pulls. Older ones are compacted: a
    /// device whose cursor is below them gets the workspace snapshot instead.
    pub operations_kept: u64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            registration: RegistrationPolicy::default(),
            login_max_failures: 5,
            login_lockout: Duration::from_secs(15 * 60),
            token_idle_timeout: Duration::from_secs(90 * DAY_SECS),
            max_body_bytes: 64 * MIB,
            operations_kept: 10_000,
        }
    }
}

impl ServerConfig {
    /// Reads the settings from environment variables, falling back to the
    /// defaults for unset ones. Invalid values are errors, so a typo cannot
    /// silently open registration.
    pub fn from_env() -> Result<Self, String> {
        let mut config = Self::default();
        if let Ok(value) = std::env::var("MLOCRAFT_REGISTRATION") {
            config.registration = RegistrationPolicy::parse(&value).ok_or_else(|| {
                format!(
                    "Invalid MLOCRAFT_REGISTRATION={value:?}; use open, first-account or closed"
                )
            })?;
        }
        if let Some(n) = positive_number("MLOCRAFT_LOGIN_MAX_FAILURES")? {
            config.login_max_failures = u32::try_from(n)
                .map_err(|_| "MLOCRAFT_LOGIN_MAX_FAILURES is too large".to_string())?;
        }
        if let Some(minutes) = positive_number("MLOCRAFT_LOGIN_LOCKOUT_MINUTES")? {
            config.login_lockout = Duration::from_secs(minutes.saturating_mul(60));
        }
        if let Some(days) = positive_number("MLOCRAFT_TOKEN_IDLE_DAYS")? {
            config.token_idle_timeout = Duration::from_secs(days.saturating_mul(DAY_SECS));
        }
        if let Some(mib) = positive_number("MLOCRAFT_MAX_BODY_MB")? {
            config.max_body_bytes = usize::try_from(mib)
                .ok()
                .and_then(|mib| mib.checked_mul(MIB))
                .ok_or_else(|| "MLOCRAFT_MAX_BODY_MB is too large".to_string())?;
        }
        if let Some(n) = positive_number("MLOCRAFT_OPERATIONS_KEPT")? {
            config.operations_kept = n;
        }
        Ok(config)
    }
}

fn positive_number(var: &str) -> Result<Option<u64>, String> {
    match std::env::var(var) {
        Ok(value) => match value.trim().parse::<u64>() {
            Ok(n) if n > 0 => Ok(Some(n)),
            _ => Err(format!(
                "Invalid {var}={value:?}; expected a positive number"
            )),
        },
        Err(_) => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_policy_parsing() {
        assert_eq!(
            RegistrationPolicy::parse("open"),
            Some(RegistrationPolicy::Open)
        );
        assert_eq!(
            RegistrationPolicy::parse(" First-Account "),
            Some(RegistrationPolicy::FirstAccountOnly)
        );
        assert_eq!(
            RegistrationPolicy::parse("closed"),
            Some(RegistrationPolicy::Closed)
        );
        assert_eq!(RegistrationPolicy::parse("yes"), None);
        assert_eq!(
            RegistrationPolicy::default(),
            RegistrationPolicy::FirstAccountOnly
        );
    }
}
