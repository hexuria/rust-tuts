// expect-error: E0596
// Lesson section 7: quiz. Calling an FnMut closure needs a `let mut` binding.

fn main() {
    let mut count = 0;
    let tick = || count += 1;
    tick();
    println!("{count}");
}
