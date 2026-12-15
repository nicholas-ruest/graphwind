#![forbid(unsafe_code)]
use gw_types::TraceEvent;
use sha2::{Digest, Sha256};
pub fn receipt(events: &[TraceEvent]) -> String {
    let bytes = serde_json::to_vec(events).expect("trace is serializable");
    let mut hash = Sha256::new();
    hash.update(b"graphwind-trace-v1\0");
    hash.update(bytes);
    format!("{:x}", hash.finalize())
}
pub fn ordinal_chain(events: &[TraceEvent]) -> bool {
    events
        .iter()
        .enumerate()
        .all(|(index, event)| event.ordinal == index as u32 + 1)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receipt_changes_with_trace() {
        let event = TraceEvent {
            ordinal: 1,
            node: "a".into(),
            phase: "start".into(),
            principal: "p".into(),
            lease: None,
            detail: "x".into(),
        };
        assert_ne!(receipt(std::slice::from_ref(&event)), receipt(&[]));
        assert!(ordinal_chain(&[event]))
    }
}
