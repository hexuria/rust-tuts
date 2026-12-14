// Lesson section 1: Generics and monomorphization (quiz)
// expect-error: E0308

fn id<T>(x: T) -> T { x }

fn main() {
    let f = id;
    let a = f(1);
    let b = f("one");
    println!("{a} {b}");
}
