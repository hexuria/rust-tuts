// expect-error: E0308
// Lesson section 1: No truthiness. rustc: mismatched types, expected `bool`, found integer

fn main() {
    let n = 3;
    if n { println!("non-zero"); }
}
