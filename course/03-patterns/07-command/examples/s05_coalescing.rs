// Lesson section 5: Undo and redo stacks
// Coalescing keystrokes into one undo step per word.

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
        self.redo.clear();
        if let (Some(Edit::Insert { at, text }), Edit::Insert { at: new_at, text: new_text }) =
            (self.undo.last_mut(), &edit)
        {
            // continues the previous insert, and does not start a new word
            if *at + text.len() == *new_at && !new_text.starts_with(' ') {
                text.push_str(new_text);
                return;
            }
        }
        self.undo.push(edit);
    }
    fn undo(&mut self, doc: &mut String) -> bool {
        let Some(edit) = self.undo.pop() else { return false };
        edit.inverse().apply(doc);
        self.redo.push(edit);
        true
    }
}

fn main() {
    let mut doc = String::new();
    let mut h = History::default();
    for (i, ch) in "hello big world".char_indices() {
        h.run(&mut doc, Edit::Insert { at: i, text: ch.to_string() });
    }
    println!("{} keystrokes, {} undo steps: {:?}", doc.len(), h.undo.len(), h.undo);
    h.undo(&mut doc);
    println!("{doc:?}");
}

// expect-stdout:
// 15 keystrokes, 3 undo steps: [Insert { at: 0, text: "hello" }, Insert { at: 5, text: " big" }, Insert { at: 9, text: " world" }]
// "hello big"
