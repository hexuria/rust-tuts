// Lesson section 3: `step_by(0)` panics ("assertion failed: step != 0").
// expect: panic

fn main() {
    let v: Vec<i32> = (0..10).step_by(0).collect();
    println!("{v:?}");
}
