#![forbid(unsafe_code)]
use gw_types::{EffectKind, NodeSpec};
use thiserror::Error;
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PrincipalError {
    #[error("invalid ANS principal")]
    InvalidName,
    #[error("principal scope cannot commit this effect")]
    ScopeDenied,
}
pub fn authorize(node: &NodeSpec, observed: &str) -> Result<(), PrincipalError> {
    if !node.principal.starts_with("did:ans:") || node.principal.len() > 96 {
        return Err(PrincipalError::InvalidName);
    }
    if observed != node.principal && node.effect != EffectKind::Read {
        return Err(PrincipalError::ScopeDenied);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swap_may_read_but_not_write() {
        let mut node = gw_workflow::demo().nodes[0].clone();
        assert!(authorize(&node, "did:ans:other").is_ok());
        node.effect = EffectKind::IrreversibleWrite;
        assert_eq!(
            authorize(&node, "did:ans:other"),
            Err(PrincipalError::ScopeDenied)
        )
    }
}
