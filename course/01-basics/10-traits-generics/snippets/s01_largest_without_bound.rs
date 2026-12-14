// Lesson section 1: a type parameter with no bound supports almost nothing
// expect-error: E0369

fn largest<T>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list {
        if item > largest {        // error[E0369]: binary operation `>` cannot be applied to type `T`
            largest = item;
        }
    }
    largest
}

fn main() {
    println!("{}", largest(&[1, 2, 3]));
}
