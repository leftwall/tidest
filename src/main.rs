use tidest::render::*;
use tidest::row;

fn main() {
    let style = Style::default().italic(Some(true)).bold(Some(true));
    println!("{}Hello, world!", style);

    row![
        Widget::new_label("hello")
    ];
}
