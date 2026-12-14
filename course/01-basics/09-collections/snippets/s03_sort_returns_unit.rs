// Lesson section 3 pitfall: sort returns (), so nothing can be chained on it
// expect-error: E0599

fn main() {
    let mut v = vec![3, 1, 2];
    v.sort().reverse();
    println!("{v:?}");
}
