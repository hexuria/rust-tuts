// Lesson section 7: Matching enums with data

enum Cmd { Move { dx: i32, dy: i32 }, Say(String), Quit }

fn run(cmd: Cmd) {
    match cmd {
        Cmd::Move { dx, dy } if dx == 0 && dy == 0 => println!("noop"),
        Cmd::Move { dx, dy } => println!("move {dx},{dy}"),
        Cmd::Say(s) => println!("{s}"),
        Cmd::Quit => println!("quit"),
    }
}

fn main() {
    run(Cmd::Move { dx: 0, dy: 0 });
    run(Cmd::Move { dx: 1, dy: -2 });
    run(Cmd::Say("hello".to_string()));
    run(Cmd::Quit);
}

// expect-stdout:
// noop
// move 1,-2
// hello
// quit
