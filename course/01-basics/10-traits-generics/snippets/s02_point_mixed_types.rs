// Lesson section 2: both fields share one T, so they must have the same type
// expect-error: E0308

struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let wont_work = Point { x: 5, y: 4.0 };   // error[E0308]: mismatched types
    println!("{}", wont_work.x);
}
