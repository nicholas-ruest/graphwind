#![forbid(unsafe_code)]
use thiserror::Error;
pub const UPSTREAM_REVISION: &str = "60e2080213fef6ad4fe084eb69c8de15996f6828";
#[derive(Debug, Error, PartialEq)]
pub enum AlignmentError {
    #[error("dimension must be 1..8 and equal")]
    Dimension,
    #[error("non-finite state")]
    NonFinite,
}
pub fn cosine_gap(left: &[f64], right: &[f64]) -> Result<f64, AlignmentError> {
    if left.is_empty() || left.len() != right.len() || left.len() > 8 {
        return Err(AlignmentError::Dimension);
    }
    if left.iter().chain(right).any(|value| !value.is_finite()) {
        return Err(AlignmentError::NonFinite);
    }
    let dot = left.iter().zip(right).map(|(a, b)| a * b).sum::<f64>();
    let left_norm = left.iter().map(|value| value * value).sum::<f64>().sqrt();
    let right_norm = right.iter().map(|value| value * value).sum::<f64>().sqrt();
    if left_norm == 0.0 || right_norm == 0.0 {
        return Ok(1.0);
    }
    Ok(1.0 - (dot / (left_norm * right_norm)).clamp(-1.0, 1.0))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orthogonal_states_are_maximally_different() {
        assert!((cosine_gap(&[1.0, 0.0], &[0.0, 1.0]).unwrap() - 1.0).abs() < 1e-9)
    }

    #[test]
    fn mismatched_and_non_finite_states_are_rejected() {
        assert_eq!(
            cosine_gap(&[1.0], &[1.0, 2.0]),
            Err(AlignmentError::Dimension)
        );
        assert_eq!(
            cosine_gap(&[f64::NAN], &[1.0]),
            Err(AlignmentError::NonFinite)
        );
    }
}
