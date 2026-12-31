//! # style
//! Items for styling widgets

use std::fmt;

/// ANSI code to reset all styling
pub static RESET: &str = "\x1b[0m";

/// ANSI code to hide the cursor
pub static HIDE_CURSOR: &str = "\x1b[?25l";

/// ANSI code to show the cursor
pub static SHOW_CURSOR: &str = "\x1b[?25h";

/// ANSI code to switch to alternate screen buffer
pub static SWITCH_TO_ALT_BUFFER: &str = "\x1b[?1049h";

/// ANSI code to switch to original screen buffer
pub static SWITCH_TO_ORIGINAL_BUFFER: &str = "\x1b[?1049l";

/// ANSI code to clear screen
pub static CLEAR: &str = "\x1b[2J\x1b[3J";

/// # Style
/// Hold information about an object's styling
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Style {
    foreground: Option<Color>,
    background: Option<Color>,
    italic: Option<bool>,
    bold: Option<bool>,
    row_child_pad: i64,
    column_child_pad: i64,
    center: Option<bool>,
    fixed_coordinate: Option<(i64, i64)>,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            foreground: None,
            background: None,
            italic: None,
            bold: None,
            row_child_pad: 1, // i64 defaults to 0, so we implement Default manually
            column_child_pad: 0,
            center: None,
            fixed_coordinate: None,
        }
    }
}

impl fmt::Display for Style {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut string = String::new();
        if let Some(foreground) = self.foreground {
            string.push_str(&foreground.as_foreground())
        }
        if let Some(background) = self.background {
            string.push_str(&background.as_background());
        }

        // If it isn't specified, it's inherited from whatever crap was printed before it
        if let Some(italic) = self.italic {
            string.push_str(if italic { "\x1b[3m" } else { "\x1b[23m" });
        }
        if let Some(bold) = self.bold {
            string.push_str(if bold { "\x1b[1m" } else { "\x1b[22m" });
        }

        // Fixed coordinates
        if let Some((x, y)) = self.fixed_coordinate {
            string.push_str(&format!("\x1b[{y};{x}H"));
        }

        write!(f, "{string}")
    }
}

impl Style {
    /// Set foreground color and return self
    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }

    /// Set background color and return self
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// Set whether to be italic and return self
    pub fn italic(mut self, italic: bool) -> Self {
        self.italic = Some(italic);
        self
    }

    /// Set whether to be bold and return self
    pub fn bold(mut self, bold: bool) -> Self {
        self.bold = Some(bold);
        self
    }

    /// Set the fixed coordinate (in character cells) of the element, and return self
    pub fn fixed_coordinate(mut self, coord: (i64, i64)) -> Self {
        self.fixed_coordinate = Some(coord);
        self
    }

    /// Get the fixed coordinate
    pub(crate) fn get_fixed_coordinate(&self) -> Option<(i64, i64)> {
        self.fixed_coordinate
    }

    /// Set whether to center the content
    pub fn set_center(mut self, center: bool) -> Self {
        self.center = Some(center);
        self
    }

    /// Get whether to center the content
    pub fn get_center(&self) -> Option<bool> {
        self.center
    }

    /// Get the number of characters of padding between child Widgets in a Row
    pub fn row_child_pad(&self) -> i64 {
        self.row_child_pad
    }

    /// Get the number of lines of padding between child Widgets in a Column
    pub fn column_child_pad(&self) -> i64 {
        self.column_child_pad
    }

    /// Set the number of characters of padding between child Widgets in a Row
    pub fn set_row_child_pad(mut self, pad: i64) -> Self {
        self.row_child_pad = pad;
        self
    }

    /// Set the number of characters of padding between child Widgets in a column
    pub fn set_column_child_pad(mut self, pad: i64) -> Self {
        self.column_child_pad = pad;
        self
    }

    /// Create a new Style with this one's values, but using other's values where self's are None
    pub fn fall_back_to(&self, other: Self) -> Self {
        Self {
            foreground: if self.foreground.is_some() {
                self.foreground
            } else {
                other.foreground
            },
            background: if self.background.is_some() {
                self.background
            } else {
                other.background
            },
            bold: if self.bold.is_some() {
                self.bold
            } else {
                other.bold
            },
            italic: if self.italic.is_some() {
                self.italic
            } else {
                other.italic
            },
            center: if self.center.is_some() {
                self.center
            } else {
                other.center
            },
            ..*self
        }
    }
}

/// # Color
/// Represents possible color values
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    RGB(u8, u8, u8),
    Red,
    Green,
    Blue,
    Black,
    White,
}

impl Color {
    /// Get the ANSI foreground code of this `Color`
    pub fn as_foreground(&self) -> String {
        let mut num = match self {
            Self::Red => "31".to_string(),
            Self::Blue => "34".to_string(),
            Self::Green => "32".to_string(),
            Self::White => "37".to_string(),
            Self::Black => "30".to_string(),
            Self::RGB(r, g, b) => format!("38;2;{r};{g};{b}"),
        };
        num.insert_str(0, "\x1b[");
        num.push('m');
        num
    }

    /// Get the ANSI background code of this `Color`
    pub fn as_background(&self) -> String {
        let mut num = match self {
            Self::Red => "41".to_string(),
            Self::Blue => "44".to_string(),
            Self::Green => "42".to_string(),
            Self::White => "47".to_string(),
            Self::Black => "40".to_string(),
            Self::RGB(r, g, b) => format!("48;2;{r};{g};{b}"),
        };
        num.insert_str(0, "\x1b[");
        num.push('m');
        num
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_fallback() {
        let centered_parent = Style::default().set_center(true);
        assert!(Style::default().fall_back_to(centered_parent).get_center() == Some(true))
    }
}
