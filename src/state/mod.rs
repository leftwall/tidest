//! # state
//! Holds logic related to a state system.

pub mod event;

use super::*;

/// # State
/// State is used for capabilities that all state systems should have. It is used by the runtime
/// too run all logic written by the library implementor.
pub trait State<T>: Build
where
    T: event::Event,
{
    /// Create a new state
    fn new() -> Self;

    /// Update the state with an event
    fn update(&mut self, event: T);
}

/// # Build
/// Anything that can be converted into a tree of `Widget`s. Required by `State`.
pub trait Build {
    /// Convert self into a tree of Widgets that can be rendered.
    /// If None is returned, the program exits
    fn build(&self) -> Option<render::Widget>;
}
