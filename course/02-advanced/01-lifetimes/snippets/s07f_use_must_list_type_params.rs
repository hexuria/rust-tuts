// Lesson section 7: Trait object lifetimes and impl Trait capture
// expect-error

fn count<T>(items: Vec<T>) -> impl Fn() -> usize + use<> { // error: T missing
    let n = items.len();
    move || n
}

fn main() {
    println!("{}", count(vec![1, 2])());
}
