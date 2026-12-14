// Lesson section 6: tie the output only to the input it borrows from

fn first<'a>(x: &'a str, _y: &str) -> &'a str { x }

fn main() {
    let a = String::from("long string");
    let result;
    {
        let b = String::from("xyz");
        result = first(a.as_str(), b.as_str()); // `b` is not part of the constraint
    }
    println!("{result}");
}

// expect-stdout:
// long string
