// expect-error: E0596
// Lesson section 7: quiz option C. `&mut v[0]` needs `let mut v`.

fn main() {
    let v: Vec<String> = vec![String::from("a")];
    let s: String = std::mem::take(&mut v[0]);
}
