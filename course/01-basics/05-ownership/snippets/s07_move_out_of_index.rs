// expect-error: E0507
// Lesson section 7: rustc: cannot move out of index of `Vec<String>`

fn main() {
    let v = vec![String::from("a")];
    let first = v[0];
}
