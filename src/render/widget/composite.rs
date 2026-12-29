//! # composite
//! Holds logic for Widgets that hold other Widgets, and thus composite their children

use super::{Layout, Render, RenderContext, Style, Renderable};

impl Layout {
    /// Render a Vec of children, assuming that they're in a vertical column
    pub fn render_column(
        children: &mut Vec<Box<dyn Renderable>>,
        styling: Style,
        mut context: RenderContext,
    ) -> Render {
        let mut buffer = String::new();
        let mut width = 0;

        for child in children {
            let render = child.render(context, Some(styling));
            let render_width = render.width();
            if render_width > width {
                width = render_width;
            }

            buffer.push_str(
                format!(
                    "\x1b[{};{}H{styling}{}\n",
                    context.y,
                    context.x,
                    render.as_str()
                )
                .as_str(),
            );
            context.y += render.height as i64 + styling.column_child_pad();

            if render.height as u16 > context.max_height {
                context.max_height = 0;
            } else {
                context.max_height -= render.height as u16;
            }
        }

        Render::new(buffer, width)
    }

    /// Render a Vec of children, assuming that they're in a horizontal row
    pub fn render_row(
        children: &mut Vec<Box<dyn Renderable>>,
        styling: Style,
        mut context: RenderContext,
    ) -> Render {
        let mut buffer = String::new();
        let mut width = 0;
        context.max_width /= children.len() as u16;

        for child in children {
            let render = child.render(context, Some(styling));
            let render_width = render.width();
            width += render_width;

            buffer.push_str(
                format!(
                    "\x1b[{};{}H{styling}{}",
                    context.y,
                    context.x,
                    render.as_str()
                )
                .as_str(),
            );

            context.x += render_width as u64 + styling.row_child_pad() as u64;
        }

        Render::new(buffer, width)
    }
}
