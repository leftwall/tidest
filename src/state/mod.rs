//! # state
//! Holds logic related to a state system.

use super::*;

/// # State<T>
/// State<T> is used for capabilities that all state systems should have. It is used by the runtime
/// too run all logic written by the library implementor.
pub trait State<T> {
    /// Create a new state
    fn new() -> Self;

    /// Update the state with an event
    fn update(&mut self, event: T);

    /// Convert the State into a tree of Widgets that can be rendered
    fn build(&self) -> render::Widget;
}
