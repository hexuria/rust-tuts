// Lesson section 2: The Rust fix: pass the receiver at execute time
// Quiz: Option::take makes a second undo a no-op.

struct DeleteLast {
    n: usize,
    removed: Option<String>,
}

impl DeleteLast {
    fn execute(&mut self, doc: &mut String) {
        let start = doc.len() - self.n; // ASCII only, to keep it short
        self.removed = Some(doc.split_off(start));
    }
    fn undo(&mut self, doc: &mut String) {
        if let Some(s) = self.removed.take() {
            doc.push_str(&s);
        }
    }
}

fn main() {
    let mut doc = String::from("abc");
    let mut d = DeleteLast { n: 2, removed: None };
    d.execute(&mut doc);
    print!("{doc} ");
    d.undo(&mut doc);
    print!("{doc} ");
    d.undo(&mut doc);
    println!("{doc}");
}

// expect-stdout:
// a abc abc
