// Lesson section 3: Commands as enums: data, not code
// Quiz: an inverse applied out of order.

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

fn main() {
    let mut doc = String::from("cat");
    let edits = [
        Edit::Insert { at: 0, text: "a ".into() },
        Edit::Delete { at: 2, text: "c".into() },
        Edit::Insert { at: 2, text: "b".into() },
    ];
    for e in &edits {
        e.apply(&mut doc);
    }
    print!("{doc} | ");
    edits[1].inverse().apply(&mut doc);
    println!("{doc}");
}

// expect-stdout:
// a bat | a cbat
