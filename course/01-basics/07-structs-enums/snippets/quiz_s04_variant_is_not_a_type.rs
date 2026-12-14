// Lesson section 4: variants are not types
// expect-error: E0573

enum Message {
    Quit,
    Move { x: i32, y: i32 },
}

fn area_of(m: Message::Move) -> i32 { 0 }

fn main() {}
