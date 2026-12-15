#![forbid(unsafe_code)]
use gw_types::JoinMode;
use thiserror::Error;
#[derive(Debug, Error, PartialEq)]
pub enum JoinError {
    #[error("no branch state")]
    Empty,
    #[error("branch vectors have incompatible dimensions")]
    Dimension,
    #[error("branch state is incoherent: {0:.3}")]
    Divergent(f64),
}
pub fn admit(
    mode: JoinMode,
    expected: usize,
    states: &[Vec<f64>],
    threshold: f64,
) -> Result<Vec<f64>, JoinError> {
    if states.is_empty() {
        return Err(JoinError::Empty);
    }
    if states
        .iter()
        .any(|state| state.len() != states[0].len() || state.iter().any(|value| !value.is_finite()))
    {
        return Err(JoinError::Dimension);
    }
    let required = match mode {
        JoinMode::All => expected,
        JoinMode::Any => 1,
        JoinMode::Quorum => (expected / 2) + 1,
    };
    if states.len() < required {
        return Err(JoinError::Empty);
    }
    let dimensions = states[0].len();
    let mean: Vec<f64> = (0..dimensions)
        .map(|i| states.iter().map(|state| state[i]).sum::<f64>() / states.len() as f64)
        .collect();
    let spread = states
        .iter()
        .flat_map(|state| state.iter().zip(&mean).map(|(a, b)| (a - b).abs()))
        .fold(0.0, f64::max);
    if spread > threshold {
        return Err(JoinError::Divergent(spread));
    }
    Ok(mean)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_divergent_join() {
        assert!(matches!(
            admit(JoinMode::All, 2, &[vec![0.0, 1.0], vec![1.0, 0.0]], 0.3),
            Err(JoinError::Divergent(_))
        ))
    }
}
