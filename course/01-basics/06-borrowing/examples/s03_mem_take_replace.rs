// Lesson section 3: moving a value out from behind &mut by swapping something in

use std::mem;
fn take_all(v: &mut Vec<i32>) -> Vec<i32> { mem::take(v) }  // leaves Vec::new()
fn swap_name(name: &mut String, new: &str) -> String {
    mem::replace(name, new.to_string())                         // returns the old value
}

fn main() {
    let mut v = vec![1, 2, 3];
    let all = take_all(&mut v);
    println!("{all:?} {v:?}");      // [1, 2, 3] []
    let mut name = String::from("Ferris");
    let old = swap_name(&mut name, "Corro");
    println!("{old} -> {name}");    // Ferris -> Corro
}

// expect-stdout:
// [1, 2, 3] []
// Ferris -> Corro
