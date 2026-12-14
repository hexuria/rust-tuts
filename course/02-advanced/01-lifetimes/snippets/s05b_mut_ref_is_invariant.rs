// Lesson section 5: Variance
// expect-error

fn evil<'a>(v: &mut Vec<&'static str>, s: &'a str) {
    let v2: &mut Vec<&'a str> = v; // error
    v2.push(s);
}

fn main() {
    let mut v = vec!["ok"];
    evil(&mut v, "also ok");
}
