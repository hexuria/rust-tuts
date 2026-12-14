// Lesson section 2: Capture modes and disjoint fields

fn main() {
    // shared borrow: the body only reads `s`
    let s = String::from("hello");
    let show = || println!("{s}");
    println!("still usable: {s}");
    show();

    // mutable borrow: the body mutates `n`
    let mut n = 0;
    let mut inc = || n += 1;
    inc();
    inc();
    println!("n = {n}"); // fine: the borrow ended at the last use of `inc`
    assert_eq!(n, 2);

    // by value: the body consumes `v`
    let v = vec![1, 2, 3];
    let consume = || drop(v);
    consume();
}

// expect-stdout:
// still usable: hello
// hello
// n = 2
