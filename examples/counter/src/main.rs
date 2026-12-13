use tidest::{state::{event::Event, State}, runtime::{Runtime, input::Input}, label, col};

fn main() {
    Runtime::<Counter, Message>::new().event_loop();
}

struct Counter {
    count: i64,
    exit: bool,
}

impl State<Message> for Counter {
    fn new() -> Self {
        Self {
            count: 0,
            exit: false,
        }
    }

    fn update(&mut self, event: Message) {
        match event {
            Message::Up => self.count += 1,
            Message::Down => self.count -= 1,
            Message::Exit => self.exit = true,
        }
    }

    fn build(&self) -> Option<tidest::render::Widget> {
        if self.exit {
            return None;
        }

        let mut layout = col![
            label("Welcome to my counter app! Press Up to increase the number, Down to decrease the number, and q to exit!"),
            label(self.count)
        ];
        layout.style().set_center(true);

        Some(layout)
    }
}

#[derive(Clone, Copy, Debug)]
enum Message {
    Up,
    Down,
    Exit,
}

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
