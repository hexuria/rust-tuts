// Lesson section 2: `impl Point<T>` without `impl<T>` looks for a real type named T
// expect-error: E0425

struct Point<T> {
    x: T,
    y: T,
}

impl Point<T> {                    // error[E0425]: cannot find type `T` in this scope
    fn x(&self) -> &T {
        &self.x
    }
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{} {}", p.x(), p.y);
}
