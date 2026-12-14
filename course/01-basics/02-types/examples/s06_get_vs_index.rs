// Lesson section 6: Tuples, unit, arrays and slices

fn main() {
    let a = [10, 20, 30];
    println!("{:?}", a.get(0));    // Some(10)
    println!("{:?}", a.get(10));   // None
    // a[5]       // error: this operation will panic at runtime (index out of bounds: the length is 3 but the index is 5)
}

// expect-stdout:
// Some(10)
// None
