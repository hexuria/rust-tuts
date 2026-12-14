// Lesson section 1: quiz follow-up. A nested fn cannot see a local `let`,
// but it can use a `const`, because a const is an item.

fn main() {
    const FACTOR: i32 = 3;
    fn triple(x: i32) -> i32 { x * FACTOR }
    println!("{}", triple(2));
}

// expect-stdout:
// 6
