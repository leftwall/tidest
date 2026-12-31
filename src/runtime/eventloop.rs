//! # eventloop
//! Private module for event loop logic

use super::*;
use crate::render::RenderContext;
use crate::render::style::*;
use input::{enter_raw_mode, exit_raw_mode, set_stdin_nonblocking, set_stdin_blocking};

use std::io::{Read, Write, stdout, stdin};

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

        exit_raw_mode();
        set_stdin_blocking();
        self.send_exit_signals(); // show debug info before switching to user's buffer, to avoid
                                  // clutter
        print!("{SWITCH_TO_ORIGINAL_BUFFER}{SHOW_CURSOR}");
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

    // Send exit signals and alert the user if that failed
    fn send_exit_signals(&mut self) {
        let mut success = true;
        println!();

        for sender in &mut self.exit_channels {
            print!("Sending signal... ");
            match sender.send(()) {
                Ok(()) => println!("Ok!"),
                Err(e) => { println!("Error {e:?}!"); success = false; }
            }
        }

        // If sending exit signal didn't succeed, await user input
        if !success {
            println!("Some of the thread exit signals didn't send properly. Some background threads may still be running!\nPress enter to continue.");
            let _ = stdout().flush();
            let _ = stdin().read_exact(&mut [0]);
        }
    }
}
