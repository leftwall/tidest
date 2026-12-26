//! Builtin Renderable that stores a child and renders only a section of it, allowing for vertical
//! panning

use crate::render::{Renderable, RenderContext, Render};

/// Vertically scrollable view. Doesn't have styling.
#[derive(Debug)]
pub struct VerticalScroll<T>
where T: Renderable
{
    child: T,
    first_row: usize,
}

impl<T> Renderable for VerticalScroll<T>
where T: Renderable
{
    fn render(&self, context: RenderContext, parent_style: Option<crate::render::Style>) -> Render {
        // get the lines of the child's render
        let child_render = self.child.render(context, parent_style).as_str().to_string();
        let child_lines = child_render.split('\n').into_iter().collect::<Vec<_>>();
        let mut last_row = self.first_row + context.max_height as usize;
        last_row -= 1;
        let mut first_row = self.first_row;
        let child_len = child_lines.len();

        // keep the indices inside the lines
        if first_row >= child_len {
            first_row = if child_len >= 2 {
                child_len - 2
            } else {
                0
            };
        }
        if last_row >= child_len {
            first_row = if child_len >= context.max_height as usize { child_len - context.max_height as usize } else { 0 };
            last_row = child_len - 1;
        }
        //return Render::from(format!("first_row is {first_row} and last_row is {last_row}. context.max_height is {}. child_len is {child_len}", context.max_height));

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

impl<T> VerticalScroll<T> where T: Renderable {
    /// Create a new VerticalScroll, with the top line being the given 0-indexed row number
    pub fn new(child: T, row: usize) -> Self {
        Self {
            child,
            first_row: row,
        }
    }

    /// Scroll down x lines
    pub fn scroll_down(&mut self, x: usize) {
        self.first_row += x;
    }

    /// Scroll up x lines, stopping early if x is greater than the current location
    pub fn scroll_up(&mut self, x: usize) {
        if x <= self.first_row {
            self.first_row -= x;
        } else {
            self.first_row = 0;
        }
    }

    /// Get a mutable reference to the child
    pub fn child(&mut self) -> &mut T {
        &mut self.child
    }
}
