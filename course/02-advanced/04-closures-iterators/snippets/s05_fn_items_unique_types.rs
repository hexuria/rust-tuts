// Lesson section 5: Returning and storing closures
// expect-error: E0308

fn a() -> i32 { 1 }
fn b() -> i32 { 2 }

fn main() {
    let mut f = a;
    f = b;
    // error[E0308]: mismatched types
    // note: different fn items have unique types, even if their signatures are the same
}
