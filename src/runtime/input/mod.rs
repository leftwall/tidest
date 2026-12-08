//! # input
//! Logic for getting terminal input and writing inputs to a channel

pub mod io_helpers;
pub use io_helpers::*;

use std::io::{Result as IoResult, Error, Read, stdin};

/// # Input
/// One keystroke.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Input {
    Return,
    Tab,
    Up,
    Down,
    Left,
    Right,
    Backspace,
    Escape,
    Character(char),
}

impl Input {
    /// Read a byte of input and return a new Input object.
    pub fn get() -> IoResult<Self> {
        let mut stdin = stdin();
        let mut buffer = [0];
        stdin.read_exact(&mut buffer)?;

        let character = buffer[0] as char;

        Ok(match character {
            '\n' => Self::Return,
            '\t' => Self::Tab,
            '\x1b' => Self::parse_escape()?,
            '\u{7f}' => Self::Backspace,
            _ => Self::Character(character),
        })
    }

    fn parse_escape() -> IoResult<Self> {
        let mut stdin = stdin();

        let mut buffer = [0, 0];
        if let Err(_) = stdin.read_exact(&mut buffer) {
            return Ok(Self::Escape);
        }
        if stdin.read_exact(&mut buffer).is_err() {
            return Ok(Self::Escape);
        }

        let sequence = match String::from_utf8(buffer.to_vec()) {
            Ok(seq) => seq,
            Err(e) => return Err(Error::other(e)),
        };

        Ok(match sequence.as_str() {
            "[A" => Self::Up,
            "[B" => Self::Down,
            "[C" => Self::Right,
            "[D" => Self::Left,
            _ => Self::Character(' '), // I should probably fix this later
        })
    }
}

impl From<Input> for char {
    fn from(value: Input) -> Self {
        match value {
            Input::Return => '\n',
            Input::Character(c) => c,
            Input::Tab => '\t',
            _ => ' ',
        }
    }
}
