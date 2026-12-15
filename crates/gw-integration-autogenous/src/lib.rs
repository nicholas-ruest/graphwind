#![forbid(unsafe_code)]
use gw_repair::Repair;
use thiserror::Error;
pub const UPSTREAM_REVISION: &str = "3155111ae78039c3993a544044a9cac041090ea6";
#[derive(Debug, Error, PartialEq, Eq)]
pub enum MutationError {
    #[error("mutation target is outside declared nodes")]
    Target,
    #[error("mutation does not change state")]
    Noop,
}
pub fn screen(repair: &Repair, declared_nodes: &[String]) -> Result<(), MutationError> {
    if !declared_nodes.contains(&repair.target) {
        return Err(MutationError::Target);
    }
    if repair.before == repair.after {
        return Err(MutationError::Noop);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn undeclared_target_fails_closed() {
        let repair = Repair {
            id: "x".into(),
            target: "secret".into(),
            before: "a".into(),
            after: "b".into(),
        };
        assert_eq!(
            screen(&repair, &["refund".into()]),
            Err(MutationError::Target)
        )
    }

    #[test]
    fn declared_change_passes_but_noop_fails_closed() {
        let mut repair = Repair {
            id: "lease".into(),
            target: "refund".into(),
            before: "blind".into(),
            after: "receipt-bound".into(),
        };
        assert_eq!(screen(&repair, &["refund".into()]), Ok(()));
        repair.after = repair.before.clone();
        assert_eq!(
            screen(&repair, &["refund".into()]),
            Err(MutationError::Noop)
        );
    }
}
