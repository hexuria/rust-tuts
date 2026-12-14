// Lesson section 2: quiz. What is printed?

fn main() {
    let mut i = 1;
    let v = loop {
        i *= 3;
        if i > 20 { break i - 1; }
    };
    println!("{v}");
}

// expect-stdout:
// 26
