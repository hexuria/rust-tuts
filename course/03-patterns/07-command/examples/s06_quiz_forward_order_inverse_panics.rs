// Lesson section 6: Macro commands and transactions
// Quiz: inverting a batch in forward order panics.
// expect: panic

#[derive(Debug, Clone)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String },
}

impl Edit {
    fn apply(&self, doc: &mut String) {
        match self {
            Edit::Insert { at, text } => doc.insert_str(*at, text),
            Edit::Delete { at, text } => {
                assert_eq!(&doc[*at..*at + text.len()], text, "stale delete");
                doc.replace_range(*at..*at + text.len(), "");
            }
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
    let mut doc = String::new();
    let steps = vec![
        Edit::Insert { at: 0, text: "ab".into() },
        Edit::Insert { at: 2, text: "cd".into() },
    ];
    for s in &steps {
        s.apply(&mut doc);
    }
    for s in &steps {
        s.inverse().apply(&mut doc); // wrong order
    }
    println!("{doc:?}");
}
