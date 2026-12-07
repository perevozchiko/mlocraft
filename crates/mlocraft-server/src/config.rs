//! Server settings read from the environment.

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

#[derive(Debug, Clone, Default)]
pub struct ServerConfig {
    pub registration: RegistrationPolicy,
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
        Ok(config)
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
