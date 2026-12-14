// Lesson section 1: The textbook shape, and why it fights the borrow checker
// Commands that store &mut Document cannot be queued: E0499 (and E0502).
// expect-error: E0499

struct Document {
    text: String,
}

trait Command {
    fn execute(&mut self);
}

struct Append<'a> {
    doc: &'a mut Document,
    s: String,
}

impl Command for Append<'_> {
    fn execute(&mut self) {
        self.doc.text.push_str(&self.s);
    }
}

fn main() {
    let mut doc = Document { text: String::new() };
    let mut queue: Vec<Box<dyn Command + '_>> = Vec::new();
    queue.push(Box::new(Append { doc: &mut doc, s: "hello".into() }));
    queue.push(Box::new(Append { doc: &mut doc, s: " world".into() }));
    for c in &mut queue {
        c.execute();
    }
    println!("{}", doc.text);
}
