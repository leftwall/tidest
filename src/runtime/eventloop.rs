//! # eventloop
//! Private module for event loop logic

use super::*;
use crate::render::RenderContext;
use crate::render::style::*;
use input::{enter_raw_mode, exit_raw_mode, set_stdin_nonblocking};

use std::io::{Write, stdout};

impl<T: State<U>, U: Event> Runtime<T, U> {
    /// Run an event loop
    pub fn event_loop(&mut self) {
        print!("{SWITCH_TO_ALT_BUFFER}");
        set_stdin_nonblocking();
        enter_raw_mode();

        let mut skip_render = false;

        loop {
            if !skip_render && self.render() {
                break;
            }
            skip_render = false;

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
            if let Ok(input) = input::Input::get()
                && let Some(event) = U::from_input(input)
            {
                self.state.update(event);
            } else {
                skip_render = true;
            }
        }

        for sender in &mut self.exit_channels {
            let _ = sender.send(());
        }

        print!("{SWITCH_TO_ORIGINAL_BUFFER}{SHOW_CURSOR}");
        exit_raw_mode();
    }

    // return whether to break the loop
    fn render(&self) -> bool {
        if let Some(mut widget) = self.state.build() {
            print!(
                "\x1b[H{CLEAR}{HIDE_CURSOR}{RESET}{}",
                widget.render(RenderContext::new(), None).as_str()
            );
            let _ = stdout().flush();
            false
        } else {
            true
        }
    }
}
