// Lesson section 6: a derive needs the same trait on every field
// expect-error: E0277

#[derive(PartialEq, Hash)]
struct Reading {
    celsius: f64,                  // error[E0277]: the trait bound `f64: Hash` is not satisfied
}

fn main() {}
