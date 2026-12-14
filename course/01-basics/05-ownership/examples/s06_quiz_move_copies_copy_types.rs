// Lesson section 6: quiz. `move` copies a Copy capture.

fn main() {
    let k = 5;
    let c = move || k + 1;
    println!("{} {k}", c());
}

// expect-stdout:
// 6 5
