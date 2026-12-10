//! # helpers
//! Module containing a few macros and functions to help quickly build Widget trees

use super::{Widget, Layout};

/// Create a new Widget with the Row Layout
#[macro_export]
macro_rules! row {
    ( $( $x:expr ),* ) => {
        {
            tidest::render::Widget::new(tidest::render::Layout::new_row())
            $(
                .add_child($x)
            )*
        }
    }
}

/// Create a new Widget with the Column Layout
#[macro_export]
macro_rules! col {
    ( $( $x:expr ),* ) => {
        {
            tidest::render::Widget::new(tidest::render::Layout::new_column())
            $(
                .add_child($x)
            )*
        }
    }
}

/// Create a new Widget with the Label Layout
pub fn label(text: impl ToString) -> Widget {
    Widget::new(Layout::Label(text.to_string()))
}
