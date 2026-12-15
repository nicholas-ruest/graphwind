#![forbid(unsafe_code)]
use gw_types::EffectKind;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use thiserror::Error;
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EffectReceipt {
    pub key: String,
    pub node: String,
    pub principal: String,
    pub kind: EffectKind,
}
#[derive(Debug, Default)]
pub struct EffectLedger {
    keys: HashSet<String>,
    pub receipts: Vec<EffectReceipt>,
}
#[derive(Debug, Error, PartialEq, Eq)]
pub enum EffectError {
    #[error("duplicate committed effect: {0}")]
    Duplicate(String),
}
impl EffectLedger {
    pub fn commit(&mut self, receipt: EffectReceipt) -> Result<(), EffectError> {
        if !self.keys.insert(receipt.key.clone()) {
            return Err(EffectError::Duplicate(receipt.key));
        }
        self.receipts.push(receipt);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_key_is_rejected() {
        let receipt = EffectReceipt {
            key: "k".into(),
            node: "n".into(),
            principal: "p".into(),
            kind: EffectKind::IrreversibleWrite,
        };
        let mut ledger = EffectLedger::default();
        assert!(ledger.commit(receipt.clone()).is_ok());
        assert_eq!(
            ledger.commit(receipt),
            Err(EffectError::Duplicate("k".into()))
        )
    }
}
