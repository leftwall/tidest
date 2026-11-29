//! # helpers
//! Module containing a few macros to help quickly build Widget trees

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
