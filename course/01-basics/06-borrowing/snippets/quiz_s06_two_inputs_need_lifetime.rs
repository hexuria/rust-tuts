// Lesson section 6 quiz: two reference inputs and no self
// expect-error: E0106

fn pick(a: &[i32], b: &[i32]) -> &i32 {
    if a.len() > b.len() { &a[0] } else { &b[0] }
}

fn main() {}
