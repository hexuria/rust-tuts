// Lesson section 1: Static and dynamic dispatch

use std::fmt::Display;

// 1. Generic: one copy per concrete T (monomorphized)
fn show_generic<T: Display>(x: &T) -> String {
    format!("[{x}]")
}

// 2. impl Trait in argument position: sugar for the same generic
fn show_impl(x: &impl Display) -> String {
    format!("[{x}]")
}

// 3. Trait object: one copy, calls go through the vtable
fn show_dyn(x: &dyn Display) -> String {
    format!("[{x}]")
}

fn main() {
    assert_eq!(show_generic(&1), "[1]");
    assert_eq!(show_impl(&"a"), "[a]");
    assert_eq!(show_dyn(&2.5), "[2.5]");
    // turbofish works on the generic version only
    assert_eq!(show_generic::<u8>(&7), "[7]");
    println!("ok");
}

// expect-stdout:
// ok
