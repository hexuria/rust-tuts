// Primer: Before the exercises
// The items borrow from the data ('a), not from the iterator itself
struct Items<'a> {
    rest: &'a [String],
}

impl<'a> Iterator for Items<'a> {
    type Item = &'a String;

    fn next(&mut self) -> Option<&'a String> {
        let (first, rest) = self.rest.split_first()?;
        self.rest = rest;
        Some(first)
    }
}

fn main() {
    let data = vec!["x".to_string(), "y".to_string()];
    let first;
    {
        let mut it = Items { rest: &data };
        first = it.next().unwrap();
    } // the iterator is gone here
    println!("{first}"); // x
}

// expect-stdout:
// x
