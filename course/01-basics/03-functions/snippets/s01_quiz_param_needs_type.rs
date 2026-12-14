// expect-error
// Lesson section 1: quiz. Every parameter needs a type: a parse error.
// rustc: error: expected one of `:`, `@`, or `|`, found `,`

fn add(a, b: i32) -> i32 { a + b }
