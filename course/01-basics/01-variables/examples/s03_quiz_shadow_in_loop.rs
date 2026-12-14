// Lesson section 3: Shadowing vs `mut` (quiz)

fn main() {
    let mut n = 1;
    for i in 0..3 {
        let n = n + i;
        print!("{n} ");
    }
    n += 10;
    println!("| {n}");
}

// expect-stdout:
// 1 2 3 | 11
