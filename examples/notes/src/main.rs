//! A simple note-taking interface to demonstrate dynamically-built layouts
use tidest::{
    col, label,
    render::style::Color,
    render::{Interface, Widget},
    row,
    runtime::{Runtime, input::Input},
    state::{State, VerticalScroll, event::Event},
    vertical_pad,
};

fn main() {
    // Run an event loop using Tidest's Runtime
    Runtime::<App, Message>::new().event_loop();
}

// Store the state of the notes app, including the notes we've written
struct App {
    notes: VerticalScroll<Widget>,
    note_number: u64,
    buffer: String,
    exit: bool,
}

impl State<Message> for App {
    fn new() -> Self {
        Self {
            notes: VerticalScroll::new(col![], 0), // create a new scrollable view holding an empty
            // column
            note_number: 1,
            buffer: String::new(),
            exit: false,
        }
    }

    // Process user events
    fn update(&mut self, event: Message) {
        match event {
            Message::Exit => self.exit = true,
            Message::Type(input) => self.type_character(input),
            Message::Enter => {
                self.notes
                    .child()
                    .borrow_mut()
                    .add_child(label(format!("{}. {}", self.note_number, self.buffer)));
                self.buffer.clear();
                self.note_number += 1;
            }
            Message::Up => self.notes.scroll_up(1),
            Message::Down => self.notes.scroll_down(1),
        }
    }

    // Dynamically build the interface
    fn build(&self) -> Option<Interface> {
        if self.exit {
            return None;
        }

        Some(Box::new(col![
            label("Notes! Hit Escape to exit."),
            vertical_pad(1),
            // build the typing prompt
            {
                let mut prompt = row![label("Type a note: "), label(&self.buffer)];
                prompt.style().foreground(Color::Red).italic(true);
                prompt
            },
            vertical_pad(1),
            self.notes.text() // get an owned handle to the scrolling view that can be rendered
        ]))
    }
}

impl App {
    // process typed input (called by State::update())
    fn type_character(&mut self, input: Input) {
        match input {
            Input::Character(c) => self.buffer.push(c),
            Input::Backspace => {
                self.buffer.pop();
            }
            _ => unreachable!(),
        }
    }
}

// Actions the user can take
#[derive(Debug, Clone)]
enum Message {
    Type(Input),
    Up,
    Down,
    Enter,
    Exit,
}

// Convert key presses into actions
impl Event for Message {
    fn from_input(input: Input) -> Option<Self> {
        match input {
            Input::Left | Input::Right => None,
            Input::Escape => Some(Self::Exit),
            Input::Return => Some(Self::Enter),
            Input::Up => Some(Self::Up),
            Input::Down => Some(Self::Down),
            _ => Some(Self::Type(input)),
        }
    }
}
