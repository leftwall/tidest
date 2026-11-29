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
        ]
    ];

    interface.style().foreground(Color::Red).bold(true);
    let render = interface.render(RenderContext::new());
    println!("{}{RESET}", render.as_str());
}
