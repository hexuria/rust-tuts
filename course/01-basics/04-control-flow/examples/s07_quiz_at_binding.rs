// Lesson section 7: quiz. What does this print for x = 7?

fn main() {
    let x = 7;
    match x {
        1..=5 | 10 => println!("a"),
        n @ (6 | 7) => println!("b{n}"),
        n if n > 5 => println!("c"),
        _ => println!("d"),
    }
}

// expect-stdout:
// b7
