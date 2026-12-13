//! # runtime
//! Holds logic to take input, interact with the state, and run an event loop

mod channels;
mod eventloop;
pub mod input;

use super::state::{State, event::Event};

use std::sync::mpsc::{Receiver, Sender};

/// # Runtime<T, U>
/// Handles all runtime logic, including event handling and event loop.
pub struct Runtime<T, U>
where
    T: State<U>,
    U: Event,
{
    exit_channels: Vec<Sender<()>>,
    event_channels: Vec<Receiver<Option<U>>>,
    state: T,
}

impl<T: State<U>, U: Event> Runtime<T, U> {
    /// Create a new Runtime.
    /// The state is automatically constructed using the generic arguments.
    pub fn new() -> Self {
        Self {
            exit_channels: Vec::new(),
            event_channels: Vec::new(),
            state: T::new(),
        }
    }
}
