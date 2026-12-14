// Primer: Before the exercises
// expect-error: E0308
fn main() {
    let xs = [4, -2, 9, 0];
    let mut lo = xs[0];
    for x in &xs {
        if x < lo {            // error[E0308]: mismatched types (x is &i32, lo is i32)
            lo = *x;
        }
    }
    println!("{lo}");
}
