// Lesson section 2: Non-lexical lifetimes, a borrow ends at its last use

fn main() {
    // Compiles: `first` is last used before the push.
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("{first}");   // last use of `first`: the shared borrow ends here
    v.push(4);             // &mut v is fine now
    println!("{v:?}");     // [1, 2, 3, 4]
}

// expect-stdout:
// 1
// [1, 2, 3, 4]
