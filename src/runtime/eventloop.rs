//! # eventloop
//! Private module for event loop logic

use super::*;
use crate::render::RenderContext;
use crate::render::style::*;

impl<T: State<U>, U: Event> Runtime<T, U> {
    /// Run an event loop
    pub fn event_loop(&mut self) {
        print!("{SWITCH_TO_ALT_BUFFER}");
        loop {
            if let Some(widget) = self.state.build() {
                print!("{CLEAR}{}", widget.render(RenderContext::new()).as_str());
            } else {
                break;
            }

            let mut should_continue = false;
            for receiver in &mut self.event_channels {
                // if you receive something, check if it has an event
                if let Ok(received) = receiver.try_recv() {
                    // if there is an event, update and render. otherwise, just render
                    if let Some(event) = received {
                        self.state.update(event);
                    }

                    should_continue = true;
                }
            }
            // Render before waiting for user input
            if should_continue {
                continue;
            }

            // get input
            if let Ok(input) = input::Input::get() {
                self.state.update(U::from(input));
            }
        }

        for sender in &mut self.exit_channels {
            let _ = sender.send(());
        }

        print!("{SWITCH_TO_ORIGINAL_BUFFER}");
    }
}
