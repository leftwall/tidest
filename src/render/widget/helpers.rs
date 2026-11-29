//! # helpers
//! Module containing a few macros to help quickly build Widget trees

/// Create a new Widget with the Row Layout
#[macro_export]
macro_rules! row {
    ( $( $x:expr ),* ) => {
        {
            let mut row = tidest::render::Widget::new(tidest::render::Layout::new_row());

            $(
                row.add_child($x);
            )*

            row
        }
    }
}

/// Create a new Widget with the Column Layout
#[macro_export]
macro_rules! col {
    ( $( $x:expr ),* ) => {
        {
            let mut column = tidest::render::Widget::new(tidest::render::Layout::new_column());

            $(
                column.add_child($x);
            )*

            column
        }
    }
}
