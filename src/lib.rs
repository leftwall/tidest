//! # Tidest
//! Tidest is a simple(ish) framework for building TUIs in Rust without mouse input. It provides
//! rendering, state (including input), and a runtime to tie it all together. The architecture is
//! heavily inspired by the Iced GUI framework.

pub mod render;
pub mod runtime;
pub mod state;

pub use render::{label, vertical_pad};
