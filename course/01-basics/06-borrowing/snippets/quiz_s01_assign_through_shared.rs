// Lesson section 1 quiz: a reassignable binding still holds a shared reference
// expect-error: E0594

fn main() {
    let a = 1;
    let b = 2;
    let mut r = &a;   // line A
    r = &b;           // line B
    *r = 3;           // line C
}
