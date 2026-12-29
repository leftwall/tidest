//! Builtin Renderable that stores a child and renders only a section of it, allowing for vertical
//! panning

use crate::render::{Render, RenderContext, Renderable};

use std::cell::RefCell;
use std::rc::Rc;

/// Vertically scrollable view. Doesn't have its own styling.
#[derive(Debug)]
pub struct VerticalScroll<T>
where
    T: Renderable,
{
    inner: Rc<RefCell<ScrollingView<T>>>, // Shared ownership because scroll bounds checking happens
                                          // at render, and if it's scrolled too far it should
                                          // update the main VerticalScroll
}

impl<T> VerticalScroll<T>
where
    T: Renderable,
{
    /// Create a new VerticalScroll, with the top line being the given 0-indexed row number
    pub fn new(child: T, row: usize) -> Self {
        Self {
            inner: Rc::new(RefCell::new(ScrollingView {
                child: Rc::new(RefCell::new(child)),
                first_row: row,
            })),
        }
    }

    /// Scroll down x lines
    pub fn scroll_down(&mut self, x: usize) {
        self.inner.borrow_mut().first_row += x;
    }

    /// Scroll up x lines, stopping early if x is greater than the current location
    pub fn scroll_up(&mut self, x: usize) {
        if x <= self.inner.borrow().first_row {
            self.inner.borrow_mut().first_row -= x;
        } else {
            self.inner.borrow_mut().first_row = 0;
        }
    }

    /// Get a mutable reference to the child
    pub fn child(&mut self) -> Rc<RefCell<T>> {
        Rc::clone(&self.inner.borrow_mut().child)
    }

    /// Get an intermediate type for storing a reference to the child during building and rendering.
    pub fn text(&self) -> VerticalScrollText<T> {
        VerticalScrollText {
            inner: Rc::clone(&self.inner),
        }
    }
}

/// Private inner type for VerticalScroll
#[derive(Debug)]
struct ScrollingView<T>
where
    T: Renderable,
{
    child: Rc<RefCell<T>>,
    first_row: usize,
}

/// An intermediate type used during building and rendering. It is created by the
/// VerticalScroll::text() method to avoid lifetime errors.
#[derive(Clone, Debug)]
pub struct VerticalScrollText<T: Renderable> {
    inner: Rc<RefCell<ScrollingView<T>>>, // Hold a safe reference to the VerticalScroll's inner
                                          // type
}

// Where the scroll is actually rendered
impl<T> Renderable for VerticalScrollText<T>
where
    T: Renderable,
{
    fn render(
        &mut self,
        mut context: RenderContext,
        parent_style: Option<crate::render::Style>,
    ) -> Render {
        // offset the vertical location of the lines
        context.y -= self.inner.borrow().first_row as i64;

        // get the lines of the child's render
        let child_render = self
            .inner
            .borrow_mut()
            .child
            .borrow_mut()
            .render(context, parent_style);
        let child_render = child_render.as_str().to_string();
        let child_lines = child_render.split('\n').into_iter().collect::<Vec<_>>();
        let mut last_row = self.inner.borrow_mut().first_row + context.max_height as usize;
        last_row -= 1;
        let mut first_row = self.inner.borrow().first_row;
        let child_len = child_lines.len();

        // keep the indices inside the lines
        if first_row >= child_len {
            first_row = if child_len >= 2 { child_len - 2 } else { 0 };
        }
        if last_row >= child_len {
            first_row = if child_len >= context.max_height as usize {
                child_len - context.max_height as usize
            } else {
                0
            };
            self.inner.borrow_mut().first_row = first_row; // if you can't render below, remember for the next frame.
            // The scroll will stay in place until moved again.
            last_row = child_len - 1;
        }

        // cut out the lines decided by self.first_row and last_row
        let cutout = &child_lines[first_row..last_row];
        let mut text = String::new();
        for line in cutout {
            text.push_str(line);
            text.push('\n');
        }

        // Remove trailing newline
        text.pop();

        Render::new(text, cutout.len())
    }
}
