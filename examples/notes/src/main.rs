/// A very simple Notes app to demonstrate a more complex UI with Tidest

use tidest::{state::{event::Event, State}, runtime::{Runtime, input::Input}, label, col, row, render::style::Color};

fn main() {
    // Run an event loop using Tidest's Runtime
    Runtime::<App, Message>::new().event_loop();
}

// Store the state of the notes app, including the notes we've written
struct App {
    notes: Vec<String>,
    buffer: String,
    exit: bool,
}

impl State<Message> for App {
    fn new() -> Self {
        Self {
            notes: Vec::new(),
            buffer: String::new(),
            exit: false,
        }
    }

    fn update(&mut self, event: Message) {
        match event {
            Message::Exit => self.exit = true,
            Message::Type(input) => self.type_character(input),
            Message::Enter => {
                self.notes.push(format!("{}. {}", self.notes.len() + 1, self.buffer));
                self.buffer.clear();
            }
        }
    }

    fn build(&self) -> Option<tidest::render::Widget> {
        if self.exit {
            return None;
        }

        let mut layout = col![
            label("Notes! Hit Escape to exit."),
            label(""),
            row![
                label("Type a note: "),
                label(&self.buffer)
            ]
        ];

        for note in &self.notes {
            layout = layout.add_child(label("")).add_child(label(note));
        }

        Some(layout)
    }
}

impl App {
    fn type_character(&mut self, input: Input) {
        match input {
            Input::Character(c) => self.buffer.push(c),
            Input::Backspace => { self.buffer.pop(); }
            _ => unreachable!(),
        }
    }
}

// Actions the user can take
#[derive(Debug, Clone)]
enum Message {
    Type(Input),
    Enter,
    Exit,
}

// Convert key presses into actions
impl Event for Message {
    fn from_input(input: Input) -> Option<Self> {
        match input {
            Input::Up | Input::Down | Input::Left | Input::Right => None,
            Input::Escape => Some(Self::Exit),
            Input::Return => Some(Self::Enter),
            _ => Some(Self::Type(input))
        }
    }
}
