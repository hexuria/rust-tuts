// Lesson section 3: deriving Copy on a struct with a String field
// expect-error: E0204

#[derive(Clone, Copy)]
struct Named { name: String }

fn main() {}
