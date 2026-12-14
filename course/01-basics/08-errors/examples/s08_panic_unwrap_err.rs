// Lesson section 8: unwrap on Err panics, showing the error's Debug form
// Panics with: called `Result::unwrap()` on an `Err` value: "boom"
// expect: panic

fn main() {
    let r: Result<i32, String> = Err("boom".into());
    r.unwrap();
}
