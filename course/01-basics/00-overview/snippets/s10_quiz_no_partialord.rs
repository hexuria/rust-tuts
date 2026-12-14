// Overview section 10: Traits and generics (quiz: largest without the PartialOrd bound)
// expect-error: E0369

fn largest<T: Copy>(list: &[T]) -> T {
    let mut best = list[0];
    for &x in list {
        if x > best {          // error[E0369]: binary operation `>` cannot be applied to type `T`
            best = x;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 2]));
}
