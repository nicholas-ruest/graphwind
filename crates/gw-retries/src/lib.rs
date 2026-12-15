#![forbid(unsafe_code)]
use thiserror::Error;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryDecision {
    pub attempt: u8,
    pub delay_ms: u32,
}
#[derive(Debug, Error, PartialEq, Eq)]
pub enum RetryError {
    #[error("retry budget exhausted")]
    Exhausted,
}
pub fn next(current: u8, max: u8) -> Result<RetryDecision, RetryError> {
    if current >= max {
        return Err(RetryError::Exhausted);
    }
    let delay = 100u32.saturating_mul(1u32 << current.min(8));
    Ok(RetryDecision {
        attempt: current + 1,
        delay_ms: delay,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backoff_is_bounded() {
        assert_eq!(
            next(1, 3).unwrap(),
            RetryDecision {
                attempt: 2,
                delay_ms: 200
            }
        );
        assert_eq!(next(3, 3), Err(RetryError::Exhausted))
    }
}
