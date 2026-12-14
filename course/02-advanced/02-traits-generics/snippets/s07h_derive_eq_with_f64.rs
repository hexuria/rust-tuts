// Lesson section 7: Operator and conversion traits
// expect-error: E0277
// `f64` is not `Eq`, so neither is a struct holding one.

#[derive(PartialEq, Eq)]
struct Reading {
    value: f64,
}

fn main() {}
