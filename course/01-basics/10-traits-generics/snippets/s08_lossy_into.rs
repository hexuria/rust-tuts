// Lesson section 8: no From for conversions that can lose information
// expect-error: E0277

fn main() {
    let big: i64 = 5;
    let small: i32 = big.into();   // error[E0277]: the trait bound `i32: From<i64>` is not satisfied
    println!("{small}");
}
