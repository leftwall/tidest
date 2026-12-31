//! This file is a builtin binary target for the Tidest crate. It provides a pretty demo of most of
//! its features.

use tidest::{
    col, label, vertical_pad,
    render::Interface,
    render::style::Color,
    runtime::{Runtime, input::{Input, terminal_width}},
    state::{State, event::Event},
};

use std::thread::{spawn, sleep};
use std::sync::mpsc::{Sender, Receiver};
use std::time::Duration;

fn main() {
    let mut runtime = Runtime::<DemoApp, Message>::new().watch_size(Some(Message::Resize));

    // Handles to threading channels used to communicate with the runtime
    let channels = runtime.channel();

    // Start a clock thread that updates the state every tenth of a second
    spawn(|| clock(channels.0, channels.1));

    // run the app
    runtime.event_loop();
}

#[derive(Debug, Clone, Copy)]
struct DemoApp {
    frame_number: u64,
    resized: bool,
    quit: bool,
    color_value: i32,
    color_value_increment: i32,
}

impl State<Message> for DemoApp {
    fn new() -> Self {
        Self { frame_number: 0, resized: false, quit: false, color_value: 0, color_value_increment: 6, }
    }

    fn update(&mut self, event: Message) {
        self.resized = false;
        
        match event {
            Message::Tick => {
                self.frame_number += 1;

                // handle color value of glowing text
                self.color_value += self.color_value_increment;
                if self.color_value > 255 {
                    self.color_value_increment = -6;
                    self.color_value = 255;
                } else if self.color_value < 0 {
                    self.color_value_increment = 6;
                    self.color_value = 0;
                }
            }
            Message::Resize => self.resized = true,
            Message::Quit => self.quit = true,
        }
    }

    fn build(&self) -> Option<Interface> {
        if self.quit {
            return None;
        }
        
        // calculate where the scrolling banner should be
        let x = self.frame_number % terminal_width() as u64;

        col![
            label(format!("Tick {}", self.frame_number))
                .edit_styling(&|s| s.set_center(true)),
            vertical_pad(1),
            label("I'm moving!").edit_styling(&|s| s.fixed_coordinate((x as i64, 3))),
            label("I'm glowing!").edit_styling(&|s| s.foreground(Color::RGB(self.color_value as u8, 50, 50)).set_center(true)),
            label("I'm also glowing!").edit_styling(&|s| s.foreground(Color::RGB(50, 50, self.color_value as u8)).set_center(true))
        ].into()
    }
}

#[derive(Debug, Clone, Copy)]
enum Message {
    Tick,
    Resize,
    Quit,
}

impl Event for Message {
    fn from_input(input: Input) -> Option<Self> {
        match input {
            Input::Character('q') => Some(Self::Quit),
            _ => None,
        }
    }
}

fn clock(sender: Sender<Option<Message>>, receiver: Receiver<()>) {
    let delay = Duration::from_millis(100);

    loop {
        // Check if the app has exited
        if receiver.try_recv().is_ok() { break; }

        sleep(delay);

        let _ = sender.send(Some(Message::Tick));
    }
}
