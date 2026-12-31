//! The part of the engine that opens a window (ADR-0153): it shows the picture of a program while it performs, and
//! beside it its graph, its text and the Controls, triggers and cues with which one plays it.
//!
//! What the program gives is what `fugator play` gives: the window neither chooses its clock nor its size, and whoever
//! moves a Control writes a line of a script (ADR-0091), so that a recording computes the same performance again.

pub mod areas;
mod beamers;
mod canvas;
pub mod cues;
pub mod desk;
mod fonts;
pub mod kept;
pub mod keys;
pub mod learning;
pub mod light;
mod listed;
mod log;
pub mod mapping;
pub mod mouse;
pub mod paint;
pub mod performer;
pub mod press;
pub mod projector;
pub mod report;
pub mod sheet;
mod shell;
pub mod start;
pub mod text;
pub mod texts;
pub mod thrown;
pub mod touch;
pub mod versions;

pub use fonts::of_this_computer;
pub use performer::Parts;
pub use shell::{Wish, show};
