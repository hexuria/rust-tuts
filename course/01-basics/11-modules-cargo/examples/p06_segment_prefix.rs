// Primer: Before the exercises
// expect-stdout:
// true
// false
// true
// true

/// Is module `path` the module `scope` or inside it?
fn is_within(path: &str, scope: &str) -> bool {
    path == scope
        || path
            .strip_prefix(scope)
            .is_some_and(|rest| rest.starts_with("::"))
}

fn main() {
    // A plain string prefix test gets this wrong: `ab` is not inside `a`.
    println!("{}", "crate::ab".starts_with("crate::a")); // true
    println!("{}", is_within("crate::ab", "crate::a")); // false
    println!("{}", is_within("crate::a::b", "crate::a")); // true
    println!("{}", is_within("crate::a", "crate::a")); // true
}
