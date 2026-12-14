// Lesson section 6: a first explicit lifetime parameter

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let a = String::from("long string");
    {
        let b = String::from("xyz");
        let r = longest(a.as_str(), b.as_str());
        println!("{r}");          // long string: used while both are alive, fine
    }
}

// expect-stdout:
// long string
