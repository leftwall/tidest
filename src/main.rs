use tidest::render::*;
use tidest::{row, col};

fn main() {
    let mut interface = row![
        col![
            Widget::new_label("hello"),
            Widget::new_label("line 2")
        ],
        
        col![
            Widget::new_label("Col 2"),
            Widget::new_label("quadrant 4")
        ],

        Widget::new_label("This label has\n\n\n\nmultiple lines!")
    ];

    interface.style().foreground(Color::Red).bold(true).set_row_child_pad(3);
    let render = interface.render(RenderContext::new());
    println!("{CLEAR}{}{RESET}", render.as_str());
}
