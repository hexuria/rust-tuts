// Lesson section 1: `let` and immutability by default
// expect-error: E0596

fn main() {
    let s = String::from("a");
    s.push('b');          // error[E0596]: cannot borrow `s` as mutable, as it is not declared as mutable
}
