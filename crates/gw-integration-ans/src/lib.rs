#![forbid(unsafe_code)]
use thiserror::Error;
pub const UPSTREAM_REVISION: &str = "0565783df31da2d98729c27f02551f49478b8393";
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AnsError {
    #[error("ANS name must be did:ans:<lowercase-label>")]
    Invalid,
    #[error("requested scope is not advertised")]
    Scope,
}
pub fn resolve(name: &str, advertised: &[&str], required: &str) -> Result<String, AnsError> {
    let label = name.strip_prefix("did:ans:").ok_or(AnsError::Invalid)?;
    if label.is_empty()
        || label.len() > 63
        || !label
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(AnsError::Invalid);
    }
    if !advertised.contains(&required) {
        return Err(AnsError::Scope);
    }
    Ok(format!("{name}#{required}"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scope_escalation_is_rejected() {
        assert_eq!(
            resolve("did:ans:billing", &["read"], "write"),
            Err(AnsError::Scope)
        );
        assert!(resolve("did:ans:billing", &["write"], "write").is_ok())
    }

    #[test]
    fn malformed_and_oversized_names_are_rejected() {
        assert_eq!(
            resolve("billing", &["write"], "write"),
            Err(AnsError::Invalid)
        );
        let oversized = format!("did:ans:{}", "a".repeat(64));
        assert_eq!(
            resolve(&oversized, &["write"], "write"),
            Err(AnsError::Invalid)
        );
    }
}
