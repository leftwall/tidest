//! # helpers
//! Module containing a few macros and functions to help quickly build Widget trees

use super::{Layout, Widget};

/// Create a new Widget with the Row Layout
#[macro_export]
macro_rules! row {
    ( $( $x:expr ),* ) => {
        {
            let mut widget = tidest::render::Widget::new(tidest::render::Layout::new_row());
            $(
                widget.add_child($x);
            )*
            widget
        }
    }
}

/// Create a new Widget with the Column Layout
#[macro_export]
macro_rules! col {
    ( $( $x:expr ),* ) => {
        {
            let mut widget = tidest::render::Widget::new(tidest::render::Layout::new_column());
            $(
                widget.add_child($x);
            )*
            widget
        }
    }
}

/// Create a new Widget with the Label Layout
pub fn label(text: impl ToString) -> Widget {
    Widget::new(Layout::Label(text.to_string()))
}

/// Create a label with a given number of newlines. Useful for dividing sections.
pub fn vertical_pad(lines: u16) -> Widget {
    let mut text = String::new();
    for _ in 0..lines - 1 {
        text.push('\n');
    }
    label(text)
}
