// Lesson section 7: a plain `let` needs an irrefutable pattern
// expect-error: E0005

fn main() {
    let o = Some(1);
    let Some(n) = o;
    println!("{n}");
}
