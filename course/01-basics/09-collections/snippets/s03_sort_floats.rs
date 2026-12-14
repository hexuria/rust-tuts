// Lesson section 3: sort() needs Ord, and f64 is only PartialOrd
// expect-error: E0277

fn main() {
    let mut v: Vec<f64> = vec![2.5, -1.0, 3.0];
    v.sort();
    println!("{v:?}");
}
