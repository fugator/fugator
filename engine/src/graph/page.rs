//! The page.
use super::{Graph, Layout, svg};

/// The page.
pub fn page(_name: &str, _text: &str, graph: &Graph, layout: &Layout) -> String {
    svg(graph, layout)
}
