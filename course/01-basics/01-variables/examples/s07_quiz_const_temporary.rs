// Lesson section 7: `const` vs `static` (quiz)

const V: Vec<i32> = Vec::new();
fn main() {
    V.push(1);
    println!("{}", V.len());
}

// expect-stdout:
// 0
