use tidest::render::*;
use tidest::row;

fn main() {
    let mut interface = row![
        Widget::new_label("hello")
    ];

    interface.style().foreground(Color::Red).bold(true);
    let render = interface.render(&mut RenderContext::new());
    println!("{}", render.as_str());
}
