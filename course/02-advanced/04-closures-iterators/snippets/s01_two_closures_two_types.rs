// Lesson section 1: What a closure really is
// expect-error: E0308

fn main() {
    let x = 1;
    let fs = vec![move || x, move || x + 1];
    // error[E0308]: mismatched types
    // note: no two closures, even if identical, have the same type
    // help: consider boxing your closure and/or using it as a trait object
}
