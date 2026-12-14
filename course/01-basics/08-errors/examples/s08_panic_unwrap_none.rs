// Lesson section 8: unwrap on None panics
// Panics with: called `Option::unwrap()` on a `None` value
// expect: panic

fn main() {
    let v: Option<i32> = None;
    v.unwrap();
}
