//! # widget
//! This module holds the logic for widgets and their layouts.

pub mod helpers;
pub mod composite;

use super::{Style, RenderContext, Render, width};

/// # Widget
/// One UI component. Holds a layout and a style. Widgets can be nested.
/// See `Layout` for rendering.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub struct Widget {
    styling: Style,
    layout: Layout,
}

impl Widget {
    /// Create a new Widget with the given Layout
    pub fn new(layout: Layout) -> Self {
        Self {
            styling: Default::default(),
            layout,
        }
    }

    /// Create a new Widget with a Label Layout
    pub fn new_label(text: impl ToString) -> Self {
        Self {
            styling: Default::default(),
            layout: Layout::Label(text.to_string()),
        }
    }

    /// Get a mutable reference to the widget's style object
    pub fn style(&mut self) -> &mut Style {
        &mut self.styling
    }

    /// Add another widget to this widget as a child
    pub fn add_child(&mut self, child: Self) {
        self.layout.add_child(child);
    }

    /// Render this Widget into a String
    pub fn render(&self, context: RenderContext) -> Render {
        self.layout.render(self.styling, context)
    }
}

/// # Layout
/// Controls how a Widget renders, and contains the 3 main types of Widgets.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum Layout {
    /// The simplest layout. Just a piece of text, with styling provided by the Widget object.
    Label(String),

    /// A compositing layout that holds an unknown number of children and renders into a column.
    Column(Vec<Widget>),

    /// A compositing layout that holds an unknown number of children and renders into a row.
    Row(Vec<Widget>),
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
    pub fn add_child(&mut self, child: Widget) {
        match self {
            Self::Column(children) => children.push(child),
            Self::Row(children) => children.push(child),
            _ => eprintln!("WARNING: render::widget::Layout::add_child(): Labels can't have children"),
        }
    }

    /// Render this Layout with the given Style and RenderContext
    pub fn render(&self, styling: Style, context: RenderContext) -> Render {
        match self {
            Self::Label(text) => Render::new(format!("{styling}{}", text.replace('\n', format!("\n\x1b[{}C", jump_amount(context.x)).as_str())), width(text)),
            Self::Row(children) => Self::render_row(children, styling, context),
            Self::Column(children) => Self::render_column(children, styling, context),
        }
    }
}

fn jump_amount(x: u64) -> u64 {
    if x > 1 {
        x - 1
    } else {
        x
    }
}
