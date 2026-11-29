//! # render
//! Holds all logic related to widgets, layouts, styling, and rendering an interface.

pub mod style;
pub mod widget;
pub use style::*;
pub use widget::*;

use terminal_size::{Width, Height, terminal_size};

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

    /// The height of the terminal.
    pub terminal_height: u16,
}

impl RenderContext {
    /// Create a new RenderContext
    pub fn new() -> Self {
        let (Width(max_width), Height(terminal_height)) = terminal_size().expect("render::RenderContext::new(): Couldn't get terminal size");
        Self {
            x: 1,
            y: 1,
            max_width,
            terminal_height,
        }
    }
}
