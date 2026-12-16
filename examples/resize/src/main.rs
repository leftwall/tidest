/// Simple app demonstrating terminal resize detection

use tidest::{state::{event::Event, State, Build}, runtime::{Runtime, input::{Input, terminal_width, terminal_height}}, label, col};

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
            Message::Resize => *self = Self::new(),
            Message::Exit => self.exit = true,
        }
    }
}

impl Build for ResizeApp {
    fn build(&self) -> Option<tidest::render::Widget> {
        if self.exit {
            return None;
        }

        let mut layout = col![
            label("This app automatically resizes!"),
            label("This text should stay centered when you resize the terminal!"),
            label(format!("The terminal is currently {} characters wide and {} characters tall.", self.width, self.height))
        ];
        layout.style().set_center(true);

        Some(layout)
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
