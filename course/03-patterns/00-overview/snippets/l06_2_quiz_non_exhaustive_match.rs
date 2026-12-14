// Overview lesson 6: State machines (quiz)
// expect-error: E0004

enum Door { Open, Closed, Locked { code: u32 } }

fn label(d: &Door) -> &'static str {
    match d {
        Door::Open => "open",
        Door::Closed => "closed",
    }
}

fn main() {
    println!("{}", label(&Door::Locked { code: 1 }));
}
