// Lesson section 10: Recap cheat sheet

fn pick(name: &str) -> impl Fn(u64) -> u64 {
    match name {
        "half" => |c| c / 2,
        _ => |c| c,
    }
}

fn main() {
    println!("{} {}", pick("half")(10), pick("full")(10));
}

// expect-stdout:
// 5 10
