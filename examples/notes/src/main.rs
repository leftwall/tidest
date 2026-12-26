//! A simple note-taking interface to demonstrate dynamically-built layouts
use tidest::{state::{event::Event, State}, runtime::{Runtime, input::{Input, terminal_height}}, label, vertical_pad, col, row, render::style::Color, render::{Interface, VerticalScroll}};

fn main() {
    // Run an event loop using Tidest's Runtime
    Runtime::<App, Message>::new().event_loop();
}

// Store the state of the notes app, including the notes we've written
struct App {
    notes: Vec<String>,
    note_number: u64,
    buffer: String,
    exit: bool,
    note_view_line: usize,
}

impl State<Message> for App {
    fn new() -> Self {
        Self {
            notes: Vec::new(),
            note_number: 1,
            buffer: String::new(),
            exit: false,
            note_view_line: 0,
        }
    }

    // Process user events
    fn update(&mut self, event: Message) {
        match event {
            Message::Exit => self.exit = true,
            Message::Type(input) => self.type_character(input),
            Message::Enter => {
                self.notes.push(format!("{}. {}", self.note_number, self.buffer));
                self.buffer.clear();
                self.note_number += 1;
            }
            Message::Up => if self.note_view_line > 0 { self.note_view_line -= 1; panic!("went up") }
            Message::Down => {
                self.note_view_line += 1;
                let height = terminal_height() as usize;
                if self.notes.len() >= height && self.note_view_line > self.notes.len() - terminal_height() as usize {
                    self.note_view_line = self.notes.len() - 1;
                }
            }
        }
    }

    // Dynamiclly build the interface
    fn build(&self) -> Option<Interface> {
        if self.exit {
            return None;
        }

        Some(Box::new(col![
            label("Notes! Hit Escape to exit."),
            vertical_pad(1),

            // build the typing prompt
            {
                let mut prompt = row![
                    label("Type a note: "),
                    label(&self.buffer)
                ];
                prompt.style().foreground(Color::Red).italic(true);
                prompt
            },

            vertical_pad(1),

            // build the scrolling view the notes are seen in
            {
                let mut notes_view = col![];

                for note in &self.notes {
                    notes_view.add_child(label(note));
                }

                VerticalScroll::new(notes_view, self.note_view_line)
            }
        ]))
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
            _ => Some(Self::Type(input))
        }
    }
}
