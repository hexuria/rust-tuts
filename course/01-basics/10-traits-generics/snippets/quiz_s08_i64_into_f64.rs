// Lesson section 8 quiz: i64 -> f64 can lose precision, so there is no From
// expect-error: E0277

fn main() {
    let c: f64 = 1i64.into();      // error[E0277]: the trait bound `f64: From<i64>` is not satisfied
    println!("{c}");
}
