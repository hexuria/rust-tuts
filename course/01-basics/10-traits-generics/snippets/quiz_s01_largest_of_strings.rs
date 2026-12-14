// Lesson section 1 quiz: String is PartialOrd but not Copy
// expect-error: E0277

fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    let words = [String::from("pear"), String::from("fig")];
    println!("{}", largest(&words));   // error[E0277]: the trait bound `String: Copy` is not satisfied
}
