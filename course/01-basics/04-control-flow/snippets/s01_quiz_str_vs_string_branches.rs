// expect-error: E0308
// Lesson section 1: quiz option A. Branches of type &str and String do not unify.

fn main() {
    let ok = true;
    let s = if ok { "yes" } else { String::from("no") };
}
