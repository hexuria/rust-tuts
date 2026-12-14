// Lesson section 4 pitfall: ? in a main that returns ()
// expect-error: E0277

fn main() {
    let n: i32 = "4".parse()?;
    println!("{n}");
}
