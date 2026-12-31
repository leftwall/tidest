//! # io_helpers
//! Some C binds for entering raw mode and setting standard input to nonblocking.
//! This module is the reason this crate is UNIX-only.

use std::os::raw::c_int;

unsafe extern "C" {
    fn c_enter_raw_mode();
    fn c_exit_raw_mode();
    fn c_set_stdin_nonblocking();
    fn c_set_stdin_blocking();
    fn c_terminal_width() -> c_int;
    fn c_terminal_height() -> c_int;
}

/// Set the terminal to raw mode. Don't echo typed characters and send new characters directly to
/// the program without waiting for the return key.
pub fn enter_raw_mode() {
    unsafe {
        c_enter_raw_mode();
    }
}

/// Set the terminal to cooked mode. Echo typed characters and wait until return is pressed before
/// sending input to the program.
pub fn exit_raw_mode() {
    unsafe {
        c_exit_raw_mode();
    }
}

/// Set `stdin` to nonblocking. This makes it not hang when it is read and there are no bytes to
/// read.
pub fn set_stdin_nonblocking() {
    unsafe {
        c_set_stdin_nonblocking();
    }
}

/// Set `stdin` to blocking. This makes it block the program until a user types input.
pub fn set_stdin_blocking() {
    unsafe {
        c_set_stdin_blocking();
    }
}

/// Get the number of columns in the terminal
pub fn terminal_width() -> u16 {
    unsafe { c_terminal_width() as u16 }
}

/// Get the number of rows in the terminal
pub fn terminal_height() -> u16 {
    unsafe { c_terminal_height() as u16 }
}
