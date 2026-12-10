//! # channels
//! Private module for pre-written channels you can use to add common features to your app

use std::sync::mpsc::channel;

use super::*;

impl<T: State<U>, U: Event> Runtime<T, U> {
    /// Store a Receiver that is read for events
    pub fn event_channel(&mut self, receiver: Receiver<Option<U>>) -> &mut Self {
        self.event_channels.push(receiver);
        self
    }

    /// Create an exit channel and an event channel and return the sender for the event channel and
    /// the receiver for the exit channel. The unused ends are stored in the Runtime.
    pub fn channel(&mut self) -> (Sender<Option<U>>, Receiver<()>) {
        let (exit_sender, exit_receiver) = channel();
        let (event_sender, event_receiver) = channel();
        self.event_channels.push(event_receiver);
        self.exit_channels.push(exit_sender);
        (event_sender, exit_receiver)
    }
}
