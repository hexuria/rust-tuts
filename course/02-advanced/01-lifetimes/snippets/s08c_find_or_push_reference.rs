// Lesson section 8: Where the borrow checker says no
// expect-error: E0502
// The reference-returning `find_or_push` hits the same problem as case #3.

fn find_or_push<'a>(v: &'a mut Vec<String>, s: &str) -> &'a String {
    if let Some(x) = v.iter().find(|x| *x == s) {
        return x;
    }
    v.push(s.to_string());
    v.last().unwrap()
}

fn main() {
    let mut v = vec![String::from("a")];
    println!("{}", find_or_push(&mut v, "b"));
}
