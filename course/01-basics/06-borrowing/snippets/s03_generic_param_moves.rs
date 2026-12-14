// Lesson section 3: a generic parameter `T` moves a &mut argument instead of reborrowing
// expect-error: E0382

fn takes<T>(_: T) {}

fn main() {
    let mut n = 1;
    let r = &mut n;
    takes(r);        // T = &mut i32 is inferred: r is moved
    *r += 1;         // error[E0382]: use of moved value: `r`
}
