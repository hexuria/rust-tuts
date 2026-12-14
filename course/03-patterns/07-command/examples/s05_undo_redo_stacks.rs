// Lesson section 5: Undo and redo stacks
// Undo/redo as two stacks of invertible edits.

#[derive(Debug, Clone, PartialEq)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String },
}

impl Edit {
    fn apply(&self, doc: &mut String) {
        match self {
            Edit::Insert { at, text } => doc.insert_str(*at, text),
            Edit::Delete { at, text } => doc.replace_range(*at..*at + text.len(), ""),
        }
    }
    fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete { at: *at, text: text.clone() },
            Edit::Delete { at, text } => Edit::Insert { at: *at, text: text.clone() },
        }
    }
}

#[derive(Default)]
struct History {
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

impl History {
    fn run(&mut self, doc: &mut String, edit: Edit) {
        edit.apply(doc);
        self.undo.push(edit);
        self.redo.clear(); // a new edit forks the timeline
    }
    fn undo(&mut self, doc: &mut String) -> bool {
        let Some(edit) = self.undo.pop() else { return false };
        edit.inverse().apply(doc);
        self.redo.push(edit);
        true
    }
    fn redo(&mut self, doc: &mut String) -> bool {
        let Some(edit) = self.redo.pop() else { return false };
        edit.apply(doc);
        self.undo.push(edit);
        true
    }
}

fn main() {
    let mut doc = String::new();
    let mut h = History::default();
    h.run(&mut doc, Edit::Insert { at: 0, text: "one".into() });
    h.run(&mut doc, Edit::Insert { at: 3, text: " two".into() });
    h.run(&mut doc, Edit::Insert { at: 7, text: " three".into() });
    h.undo(&mut doc);
    h.undo(&mut doc);
    println!("{doc:?}, redo stack: {}", h.redo.len());
    h.redo(&mut doc);
    println!("{doc:?}, redo stack: {}", h.redo.len());
    h.run(&mut doc, Edit::Insert { at: 0, text: "> ".into() });
    println!("{doc:?}, can redo: {}", h.redo(&mut doc));
}

// expect-stdout:
// "one", redo stack: 2
// "one two", redo stack: 1
// "> one two", can redo: false
