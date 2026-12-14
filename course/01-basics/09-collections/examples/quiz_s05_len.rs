// Lesson section 5 quiz: len counts bytes

fn main() {
    let s = "día";
    println!("{} {}", s.len(), s.chars().count());
}

// expect-stdout:
// 4 3
