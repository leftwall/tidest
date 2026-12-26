//! # render
//! Holds all logic related to widgets, layouts, styling, and rendering an interface.

pub mod style;
pub mod widget;
pub use style::*;
pub use widget::*;

use super::runtime::input::{terminal_height, terminal_width};

use std::fmt::Debug;

/// # RenderContext
/// Holds information about the current rendering. Used to coordinate layouts.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct RenderContext {
    /// The current X position that the next Widget will be rendered at.
    pub x: u64,

    /// The current Y position that the next Widget will be rendered at.
    pub y: u64,

    /// The maximum width of the widget being rendered.
    pub max_width: u16,

    /// The maximum height of the widget being rendered.
    pub max_height: u16,
}

impl RenderContext {
    /// Create a new RenderContext
    pub fn new() -> Self {
        Self {
            x: 1,
            y: 1,
            max_width: terminal_width(),
            max_height: terminal_height(),
        }
    }
}

/// # Render
/// Holds information about a rendered Widget
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Render {
    /// The complete text that the Widget rendered into
    text: String,

    /// The width of the widget before styling was applied
    width: usize,

    /// The height of the widget
    height: usize,
}

impl From<String> for Render {
    /// Be cautious using this as it just splits at newlines; ANSI escape sequences are counted
    /// along with all the other text
    fn from(value: String) -> Self {
        Self {
            height: value.split('\n').count(),
            width: width(&value),
            text: value,
        }
    }
}

impl Render {
    /// Create a new Render
    pub fn new(text: String, width: usize) -> Self {
        Self {
            height: text.split('\n').count(),
            text,
            width,
        }
    }

    /// Borrow the text of the render as an &str
    pub fn as_str(&self) -> &str {
        self.text.as_str()
    }

    /// Get the width of the Render
    pub fn width(&self) -> usize {
        self.width
    }
}

/// Get the length of the longest line in a String
pub fn width(render: &String) -> usize {
    let mut width = 0;

    for line in render.split('\n') {
        let line_width = line.len();
        if line_width > width {
            width = line_width;
        }
    }

    width
}

/// Represents the ability to render something into a Render.
pub trait Renderable: Debug {
    /// Render the element into a Render
    fn render(&self, context: RenderContext, parent_style: Option<Style>) -> Render;

    /// Create an ElementHandle using this element
    fn handle<'a>(&'a self) -> ElementHandle<'a> where Self: Sized {
        ElementHandle::new(self)
    }
}

/// A prettier alias for Box<dyn Renderable>
pub type Interface = Box<dyn Renderable>;
