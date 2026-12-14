// Lesson section 4: enums with data, and enum methods

#[derive(Debug)]
enum Message {
    Quit,                       // no data
    Move { x: i32, y: i32 },     // named fields
    Write(String),              // one positional field
    ChangeColor(u8, u8, u8),   // several positional fields
}

impl Message {
    fn describe(&self) -> String {
        match self {
            Self::Quit => "quit".to_string(),
            Self::Move { x, y } => format!("move to ({x}, {y})"),
            Self::Write(text) => format!("write {text:?}"),
            Self::ChangeColor(r, g, b) => format!("color #{r:02x}{g:02x}{b:02x}"),
        }
    }
}

fn main() {
    let m = Message::ChangeColor(255, 128, 0);
    println!("{}", m.describe());   // color #ff8000
    let w = Message::Write;          // tuple variants are also constructor functions: fn(String) -> Message
    println!("{}", w(String::from("hi")).describe()); // write "hi"
    println!("{}", Message::Move { x: 1, y: -2 }.describe());
    println!("{}", Message::Quit.describe());
}

// expect-stdout:
// color #ff8000
// write "hi"
// move to (1, -2)
// quit
