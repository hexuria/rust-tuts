// Lesson section 3 pitfall: Eq can't be derived when a field is f64
// expect-error: E0277

#[derive(PartialEq, Eq)]
struct Reading { value: f64 }

fn main() {}
