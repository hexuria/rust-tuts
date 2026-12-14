// Primer: Before the exercises
// expect-error: E0382

fn take<T>(_: T) {}

fn main() {
    let mut x = 1;
    let r = &mut x;
    take(r); // T is inferred as &mut i32: `r` is moved, not reborrowed
    take(r); // error[E0382]: use of moved value: `r`
}
