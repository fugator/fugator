//! The graph as data.
use super::{Graph, Layout};
use crate::json::Json;

/// The graph with its places as data.
pub fn json(_graph: &Graph, _layout: &Layout) -> Json {
    Json::Null
}
