// Overview section 2: Traits and generics

use std::fmt::Display;
use std::ops::Add;

trait Describe {
    fn describe(&self) -> String;
}

// Blanket impl: every Display type gets Describe for free.
impl<T: Display> Describe for T {
    fn describe(&self) -> String { format!("<{self}>") }
}

// One generic function, monomorphized per T it is called with.
fn total<T>(items: &[T]) -> T
where
    T: Add<Output = T> + Copy + Default,
{
    items.iter().fold(T::default(), |acc, &x| acc + x)
}

fn main() {
    println!("{}", 42.describe());               // <42>
    println!("{}", total(&[1, 2, 3]));           // 6
    println!("{}", total(&[0.5, 0.25]));         // 0.75
}

// expect-stdout:
// <42>
// 6
// 0.75
