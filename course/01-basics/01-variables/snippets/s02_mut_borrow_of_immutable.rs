// Lesson section 2: `mut`: opting in to change
// expect-error: E0596

fn main() {
    let x = 5;
    let y = &mut x;           // error[E0596]: cannot borrow `x` as mutable, as it is not declared as mutable
}
