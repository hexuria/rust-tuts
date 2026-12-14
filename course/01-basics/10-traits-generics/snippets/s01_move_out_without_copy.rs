// Lesson section 1: without Copy, a T cannot be copied out of a borrowed slice
// expect-error: E0508

fn first<T: PartialOrd>(list: &[T]) -> T {
    list[0]                        // error[E0508]: cannot move out of type `[T]`, a non-copy slice
}

fn main() {
    let words = [String::from("b"), String::from("a")];
    println!("{}", first(&words));
}
