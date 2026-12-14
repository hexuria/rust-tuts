// Lesson section 3: Shadowing vs `mut` (quiz)

fn main() {
    let x = 1;
    let r = &x;
    let x = 2;
    println!("{r} {x}");
}

// expect-stdout:
// 1 2
