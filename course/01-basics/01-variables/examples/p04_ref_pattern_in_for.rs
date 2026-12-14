// Primer: Before the exercises
fn smallest(xs: &[i32]) -> i32 {
    let mut lo = xs[0];        // indexing panics if xs is empty
    for &x in xs {             // each item is a &i32; the &x pattern copies the i32 out
        if x < lo {
            lo = x;
        }
    }
    lo
}

fn main() {
    println!("{}", smallest(&[4, -2, 9, 0]));   // -2
}

// expect-stdout:
// -2
