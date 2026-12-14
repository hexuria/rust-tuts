// Primer: Before the exercises
// expect-error: E0499

struct Lines {
    text: String,
    buf: String,
}

impl Lines {
    // The returned &str borrows `self.buf`, so it borrows `self`.
    fn next_line(&mut self) -> Option<&str> {
        let (first, rest) = self.text.split_once('\n')?;
        self.buf.clear();
        self.buf.push_str(first);
        self.text = rest.to_string();
        Some(&self.buf)
    }
}

fn main() {
    let mut lines = Lines { text: "a\nb\n".to_string(), buf: String::new() };
    let first = lines.next_line();
    let second = lines.next_line(); // would overwrite the buffer `first` points into
    println!("{first:?} {second:?}");
}
