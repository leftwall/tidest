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
                for sender in &mut self.exit_channels {
                    let _ = sender.send(());
                }
                break;
            }

            let mut should_continue = false;
            for receiver in &mut self.event_channels {
                if let Ok(event) = receiver.try_recv() {
                    self.state.update(event);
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

        print!("{SWITCH_TO_ORIGINAL_BUFFER}");
    }
}
