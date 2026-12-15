#![forbid(unsafe_code)]
use sha2::{Digest, Sha256};
pub fn effect_key(graph: &str, run: &str, node: &str, principal: &str) -> String {
    let mut hash = Sha256::new();
    for part in [graph, run, node, principal] {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part.as_bytes())
    }
    format!("gw-{:x}", hash.finalize())
}
pub fn valid(key: &str) -> bool {
    key.len() == 67
        && key.starts_with("gw-")
        && key[3..].bytes().all(|byte| byte.is_ascii_hexdigit())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn key_binds_principal() {
        let a = effect_key("g", "r", "n", "p1");
        let b = effect_key("g", "r", "n", "p2");
        assert_ne!(a, b);
        assert!(valid(&a))
    }
}
