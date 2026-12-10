use tidest::render::*;
use tidest::{row, col, label};

fn main() {
    let mut interface = row![
        col![
            label("hello"),
            label("line 2")
        ],
        
        col![
            label("Col 2"),
            label("quadrant 4")
        ],

        label("This label has\n\n\n\nmultiple lines!")
    ];

    interface.style().foreground(Color::Red).bold(true).set_row_child_pad(3);
    let render = interface.render(RenderContext::new());
    println!("{CLEAR}{}{RESET}", render.as_str());
}
