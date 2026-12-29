/// Simple app demonstrating terminal resize detection
use tidest::{
    col, label,
    render::Interface,
    runtime::{
        Runtime,
        input::{Input, terminal_height, terminal_width},
    },
    state::{State, event::Event},
};

fn main() {
    // Run an event loop using Tidest's Runtime
    Runtime::<ResizeApp, Message>::new()
        .watch_size(Some(Message::Resize))
        .event_loop();
}

// Our state only needs to store the current terminal size
struct ResizeApp {
    width: u16,
    height: u16,
    exit: bool,
}

impl State<Message> for ResizeApp {
    fn new() -> Self {
        Self {
            width: terminal_width(),
            height: terminal_height(),
            exit: false,
        }
    }

    fn update(&mut self, event: Message) {
        match event {
            Message::Resize => *self = Self::new(), // initialize a new State to get the width and
            // height again
            Message::Exit => self.exit = true,
        }
    }

    fn build(&self) -> Option<Interface> {
        if self.exit {
            return None;
        }

        let mut layout = col![
            label("This app automatically resizes!"),
            label("This text should stay centered when you resize the terminal!"),
            label(format!(
                "The terminal is currently {} characters wide and {} characters tall.",
                self.width, self.height
            ))
        ];
        layout.style().set_center(true);

        Some(Box::new(layout))
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum Message {
    Resize,
    Exit,
}

// Only generate a Message if the user hits q to exit
impl Event for Message {
    fn from_input(input: Input) -> Option<Self> {
        if input == Input::Character('q') {
            Some(Self::Exit)
        } else {
            None
        }
    }
}
