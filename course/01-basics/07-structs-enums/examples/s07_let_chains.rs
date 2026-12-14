// Lesson section 7: let chains (edition 2024 only)

fn main() {
    let x = Some(42);
    if let Some(n) = x && n > 40 {
        println!("big {n}");
    }
}

// expect-stdout:
// big 42
