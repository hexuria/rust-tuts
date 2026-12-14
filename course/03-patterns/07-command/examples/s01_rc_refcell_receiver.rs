// Lesson section 1: The textbook shape, and why it fights the borrow checker
// The GC-language shape reproduced with Rc<RefCell<Document>>.

use std::cell::RefCell;
use std::rc::Rc;

struct Document {
    text: String,
}

trait Command {
    fn execute(&mut self);
}

struct Append {
    doc: Rc<RefCell<Document>>,
    s: String,
}

impl Command for Append {
    fn execute(&mut self) {
        self.doc.borrow_mut().text.push_str(&self.s);
    }
}

fn main() {
    let doc = Rc::new(RefCell::new(Document { text: String::new() }));
    let mut queue: Vec<Box<dyn Command>> = vec![
        Box::new(Append { doc: Rc::clone(&doc), s: "hello".into() }),
        Box::new(Append { doc: Rc::clone(&doc), s: " world".into() }),
    ];
    for c in &mut queue {
        c.execute();
    }
    println!("{}", doc.borrow().text); // hello world
}

// expect-stdout:
// hello world
