// Lesson section 2: assigning to a value while a shared borrow is live
// expect-error: E0506

fn main() {
    let mut x = 5;
    let r = &x;
    x += 1;              // error[E0506]: cannot assign to `x` because it is borrowed
    println!("{r}");
}
