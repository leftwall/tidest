//! # runtime
//! Holds logic to take input, interact with the state, and run an event loop

pub mod input;
mod eventloop;
mod channels;

use super::state::{State, event::Event};

use std::sync::mpsc::{Sender, Receiver};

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
