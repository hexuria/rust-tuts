// Lesson section 5: Undo and redo stacks
// Quiz: a new edit after an undo clears the redo stack.
// Edit and History are copied from s05_undo_redo_stacks.rs; the README block shows only main.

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

// Edit and History exactly as in the block above
fn main() {
    let ins = |at: usize, s: &str| Edit::Insert { at, text: s.to_string() };
    let mut doc = String::new();
    let mut h = History::default();
    h.run(&mut doc, ins(0, "a"));
    h.run(&mut doc, ins(1, "b"));
    h.undo(&mut doc);
    h.run(&mut doc, ins(1, "c"));
    h.redo(&mut doc);
    h.redo(&mut doc);
    println!("{doc} {}", h.undo.len());
}

// expect-stdout:
// ac 2
