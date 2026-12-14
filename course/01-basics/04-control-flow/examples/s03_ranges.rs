// Lesson section 3: for and ranges

fn main() {
    for i in (0..=10).step_by(5) { print!("{i} "); }        // 0 5 10
    println!();
    for i in (0..11).rev().step_by(3) { print!("{i} "); }   // 10 7 4 1
    println!();
    for i in (0..11).step_by(3).rev() { print!("{i} "); }   // 9 6 3 0
    println!();
    for c in 'a'..='e' { print!("{c}"); }                    // abcde
    println!();

    let len = 3usize;
    for i in (0..len).rev() { print!("{i} "); }             // 2 1 0, no usize underflow
    println!();
}

// expect-stdout:
// 0 5 10
// 10 7 4 1
// 9 6 3 0
// abcde
// 2 1 0
