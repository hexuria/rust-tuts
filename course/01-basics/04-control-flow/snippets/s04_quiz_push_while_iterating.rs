// expect-error: E0502
// Lesson section 4: quiz. The loop holds a shared borrow of `v`.

fn main() {
    let mut v = vec![1, 2, 3];
    for x in &v {
        if *x == 2 { v.push(4); }
    }
}
