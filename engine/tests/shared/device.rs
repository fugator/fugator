//! The device of the comparison with the model, for the tests that compute a program in more than one
//! way. It lies there because a part of the comparison judges the engine (ADR-0060 sentence 1).

#[path = "../../conformance/src/device.rs"]
mod step_by_step;

pub use step_by_step::StepByStep;
