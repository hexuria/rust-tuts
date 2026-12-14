// Lesson section 1: `let` and immutability by default (quiz)
// expect-error: E0596

fn main() {
    let v = Vec::new();
    v.push(1);
}
