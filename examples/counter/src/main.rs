/// A simple counter used to demonstrate basic principles of Tidest's framework
use tidest::{
    col, label,
    render::Interface,
    render::style::Color,
    runtime::{Runtime, input::Input},
    state::{State, event::Event},
};

fn main() {
    // Run an event loop using Tidest's Runtime
    Runtime::<Counter, Message>::new().event_loop();
}

// All state information
struct Counter {
    count: i64,
    exit: bool,
}

// Write state logic for Counter
impl State<Message> for Counter {
    fn new() -> Self {
        Self {
            count: 0,
            exit: false,
        }
    }

    // Take Messages (defined below) and update the state with them
    fn update(&mut self, event: Message) {
        match event {
            Message::Up => self.count += 1,
            Message::Down => self.count -= 1,
            Message::Exit => self.exit = true,
        }
    }

    // Build a tree of Widgets using the current state
    fn build(&self) -> Option<Interface> {
        // if we return None, the event loop ends
        if self.exit {
            return None;
        }

        // Build the interface
        let mut layout = col![
            label("Welcome to my counter app!"),
            label("Press Up to increase the number, Down to decrease the number, and q to exit!"),
            {
                let mut count = label(self.count);
                count.style().italic(true);
                count
            }
        ];

        // Use the Style API to center the text and make it blue
        layout.style().set_center(true).foreground(Color::Blue);

        Some(Box::new(layout))
    }
}

// The possible actions the user can take
#[derive(Clone, Copy, Debug)]
enum Message {
    Up,
    Down,
    Exit,
}

// Create the messages using Tidest's inputs
impl Event for Message {
    fn from_input(input: Input) -> Option<Self> {
        match input {
            Input::Up => Some(Self::Up),
            Input::Down => Some(Self::Down),
            Input::Character('q') => Some(Self::Exit),
            _ => None,
        }
    }
}
