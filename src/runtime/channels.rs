//! # channels
//! Private module for pre-written channels you can use to add common features to your app

use std::sync::mpsc::channel;
use std::thread::spawn;

use super::*;

impl<T: State<U>, U: Event + 'static> Runtime<T, U> {
    /// Store a Receiver that is read for events
    pub fn event_channel(mut self, receiver: Receiver<Option<U>>) -> Self {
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

    /// Constantly check for the terminal size to change, and send an optional event if it does.
    pub fn watch_size(mut self, event: Option<U>) -> Self {
        let (sender, receiver) = self.channel();

        spawn(|| Self::watch_size_thread(sender, receiver, event));

        self
    }

    fn watch_size_thread(sender: Sender<Option<U>>, receiver: Receiver<()>, event: Option<U>) {
        let mut width = input::terminal_width();
        let mut height = input::terminal_height();

        loop {
            if receiver.try_recv().is_ok() {
                break;
            }

            let local_width = input::terminal_width();
            let local_height = input::terminal_height();

            if local_width != width {
                width = local_width;
                let _ = sender.send(event.clone());
            }
            if local_height != height {
                height = local_height;
                let _ = sender.send(event.clone());
            }
        }
    }
}
