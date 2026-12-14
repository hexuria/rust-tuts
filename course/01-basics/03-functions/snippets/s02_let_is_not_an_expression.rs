// expect-error
// Lesson section 2: Statements vs expressions
// rustc: error: expected expression, found `let` statement

fn main() {
    let x = (let y = 6);
}
