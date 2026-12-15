#![forbid(unsafe_code)]
use gw_types::WorkflowSpec;
use std::collections::{HashMap, VecDeque};
use thiserror::Error;
#[derive(Debug, Error, PartialEq, Eq)]
pub enum RouteError {
    #[error("workflow contains a cycle or disconnected dependency")]
    Cycle,
}
pub fn topological(spec: &WorkflowSpec) -> Result<Vec<String>, RouteError> {
    let mut indegree: HashMap<String, usize> =
        spec.nodes.iter().map(|n| (n.id.clone(), 0)).collect();
    for edge in &spec.edges {
        *indegree.entry(edge.to.clone()).or_default() += 1
    }
    let mut ready: VecDeque<_> = spec
        .nodes
        .iter()
        .filter(|n| indegree[&n.id] == 0)
        .map(|n| n.id.clone())
        .collect();
    let mut out = Vec::new();
    while let Some(id) = ready.pop_front() {
        out.push(id.clone());
        for edge in spec.edges.iter().filter(|edge| edge.from == id) {
            let degree = indegree.get_mut(&edge.to).expect("validated node");
            *degree -= 1;
            if *degree == 0 {
                ready.push_back(edge.to.clone())
            }
        }
    }
    if out.len() != spec.nodes.len() {
        return Err(RouteError::Cycle);
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demo_has_stable_order() {
        assert_eq!(
            topological(&gw_workflow::demo()).unwrap(),
            ["classify", "policy", "refund", "notify"]
        )
    }
}
