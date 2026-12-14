// Lesson section 1: Lifetimes are constraints, not durations

fn main() {
    let mut v = vec![1, 2, 3];
    let r = &v[0];      // region of r starts here
    println!("{r}");    // ... and ends here (last use)
    v.push(4);          // fine: no live borrow overlaps this point
    println!("{v:?}");
}

// expect-stdout:
// 1
// [1, 2, 3, 4]
