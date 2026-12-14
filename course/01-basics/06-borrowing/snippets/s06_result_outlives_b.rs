// Lesson section 6: the result of longest can't be used after the shorter-lived argument dies
// expect-error: E0597

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let a = String::from("long string");
    let result;
    {
        let b = String::from("xyz");
        result = longest(a.as_str(), b.as_str()); // error[E0597]: `b` does not live long enough
    }
    println!("{result}");
}
