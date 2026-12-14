// Lesson section 6: quiz follow-up. Let chains compile in edition 2024 (this course).
// With `--edition 2021` rustc rejects them: "let chains are only allowed in Rust 2024 or later".

fn main() {
    let a = Some(3);
    if let Some(x) = a && x > 0 {
        println!("positive {x}");
    }
}

// expect-stdout:
// positive 3
