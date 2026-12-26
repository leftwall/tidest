//! # widget
//! This module holds the logic for widgets and their layouts.

pub mod composite;
pub mod helpers;
pub mod scrollable;

pub use helpers::{label, vertical_pad};
pub use scrollable::VerticalScroll;

use super::{Render, Renderable, RenderContext, Style, RESET, width};

/// # Widget
/// One UI component. Holds a layout and a style. Widgets can be nested.
/// See `Layout` for rendering.
#[derive(Debug)]
pub struct Widget {
    styling: Style,
    layout: Layout,
}

impl Renderable for Widget {
    /// Render this Widget into a String
    fn render(&self, context: RenderContext, parent_style: Option<Style>) -> Render {
        let style = if let Some(style) = parent_style {
            self.styling.fall_back_to(style)
        } else {
            self.styling
        };
        self.layout.render(style, context)
    }
}

impl Widget {
    /// Create a new Widget with the given Layout
    pub fn new(layout: Layout) -> Self {
        Self {
            styling: Default::default(),
            layout,
        }
    }

    /// Get a mutable reference to the widget's style object
    pub fn style(&mut self) -> &mut Style {
        &mut self.styling
    }

    /// Add another widget to this widget as a child. Return self
    pub fn add_child<'a, T>(&'a mut self, child: T)
    where T: Renderable + 'static {
        self.layout.add_child(Box::new(child));
    }
}

/// # Layout
/// Controls how a Widget renders, and contains the 3 main types of Widgets.
#[derive(Debug)]
pub enum Layout {
    /// The simplest layout. Just a piece of text, with styling provided by the Widget object.
    Label(String),

    /// A compositing layout that holds an unknown number of children and renders into a column.
    Column(Vec<Box<dyn Renderable>>),

    /// A compositing layout that holds an unknown number of children and renders into a row.
    Row(Vec<Box<dyn Renderable>>),
}

impl Layout {
    /// Create a new Column Layout
    pub fn new_column() -> Self {
        Self::Column(Vec::new())
    }

    /// Create a new Row Layout
    pub fn new_row() -> Self {
        Self::Row(Vec::new())
    }

    /// Add another widget to this Layout as a child. If this Layout is a Label, print a warning to
    /// stderr
    pub fn add_child<T>(&mut self, child: Box<T>)
    where T: Renderable + 'static {
        match self {
            Self::Column(children) => children.push(child),
            Self::Row(children) => children.push(child),
            _ => eprintln!(
                "WARNING: render::widget::Layout::add_child(): Labels can't have children"
            ),
        }
    }

    /// Render this Layout with the given Style and RenderContext
    pub fn render(&self, styling: Style, context: RenderContext) -> Render {
        match self {
            Self::Label(text) => Self::render_label(text, styling, context),
            Self::Row(children) => Self::render_row(children, styling, context),
            Self::Column(children) => Self::render_column(children, styling, context),
        }
    }

    fn render_label(text: &String, styling: Style, context: RenderContext) -> Render {
        let mut text = text.clone();
        let max_width = context.max_width - context.x as u16;

        if width(&text) > max_width as usize {
            text = wrap(&text, max_width as usize);
        }

        // centering and offsetting from the left edge
        // The total offset is from the edge, and the offset is from context.x
        let offset = if styling.get_center() == Some(true) {
            let width = super::width(&text);
            (context.max_width - width as u16) / 2
        } else { 0 };
        let total_offset = offset + jump_amount(context.x) as u16;

        Render::new(
            format!(
                "{}{RESET}{styling}{}",
                get_offset(offset),
                text.replace('\n', format!("\n\x1b[{total_offset}C").as_str())
            ),
            width(&text),
        )
    }
}

fn get_offset(offset: u16) -> String {
    if offset == 0 {
        String::from("")
    } else {
        format!("\x1b[{offset}C")
    }
}

fn jump_amount(x: u64) -> u64 {
    if x > 1 { x - 1 } else { x }
}

fn wrap(text: &String, max_width: usize) -> String {
    let mut new_lines = Vec::new();

    for mut line in text.split('\n') {
        while line.len() > max_width {
            let segments = line.split_at(max_width);
            line = segments.1;
            new_lines.push(segments.0.to_string());
        }
        new_lines.push(line.to_string());
    }

    new_lines.join("\n")
}

/// Store a reference to a stateful element and wrap its rendering. Used to be able to own
/// non-cloneable elements.
#[derive(Debug)]
pub struct ElementHandle<'a>(&'a dyn Renderable);

impl<'a> Renderable for ElementHandle<'a> {
    fn render(&self, context: RenderContext, parent_style: Option<crate::render::Style>) -> Render {
        self.0.render(context, parent_style)
    }
}

impl<'a> ElementHandle<'a> {
    /// Create a new ElementHandle to the given element
    pub fn new(element: &'a dyn Renderable) -> Self {
        Self(element)
    }
}
