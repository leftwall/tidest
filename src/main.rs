use tidest::render::*;
use tidest::row;

fn main() {
    let style = Style::default().italic(Some(true)).bold(Some(true));
    println!("{}Hello, world!", style);

    let render = row![
        Widget::new_label("hello")
    ].render(&mut RenderContext::new());
    println!("{}", render.as_str());
}
