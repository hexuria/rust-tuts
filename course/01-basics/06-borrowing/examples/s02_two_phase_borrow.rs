// Lesson section 2: two-phase borrows (also the final quiz of the lesson)
// `push` takes `&mut v`, the argument reads `v`, and it still compiles.

fn main() {
    let mut v = vec![1, 2, 3];
    v.push(v.len());
    println!("{v:?}");
}

// expect-stdout:
// [1, 2, 3, 3]
