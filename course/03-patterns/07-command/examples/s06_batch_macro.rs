// Lesson section 6: Macro commands and transactions
// A Batch variant: a macro command with a reverse-order inverse.

#[derive(Debug, Clone, PartialEq)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String },
    Batch(Vec<Edit>),
}

impl Edit {
    fn apply(&self, doc: &mut String) {
        match self {
            Edit::Insert { at, text } => doc.insert_str(*at, text),
            Edit::Delete { at, text } => doc.replace_range(*at..*at + text.len(), ""),
            Edit::Batch(steps) => {
                for s in steps {
                    s.apply(doc);
                }
            }
        }
    }
    fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete { at: *at, text: text.clone() },
            Edit::Delete { at, text } => Edit::Insert { at: *at, text: text.clone() },
            Edit::Batch(steps) => Edit::Batch(steps.iter().rev().map(Edit::inverse).collect()),
        }
    }
}

/// "Rename symbol": replace every occurrence of `from` with `to`, as ONE edit.
fn rename(doc: &str, from: &str, to: &str) -> Edit {
    let mut steps = Vec::new();
    // work right to left so earlier positions stay valid while we edit
    let hits: Vec<usize> = doc.match_indices(from).map(|(i, _)| i).collect();
    for &at in hits.iter().rev() {
        steps.push(Edit::Delete { at, text: from.to_string() });
        steps.push(Edit::Insert { at, text: to.to_string() });
    }
    Edit::Batch(steps)
}

fn main() {
    let mut doc = String::from("let x = 1; print(x); x += 1;");
    let mut undo: Vec<Edit> = Vec::new();

    let edit = rename(&doc, "x", "count");
    edit.apply(&mut doc);
    undo.push(edit);
    println!("{doc}");
    if let Edit::Batch(steps) = &undo[0] {
        println!("{} steps, 1 undo entry", steps.len());
    }

    let last = undo.pop().unwrap();
    last.inverse().apply(&mut doc);
    println!("{doc}");
}

// expect-stdout:
// let count = 1; print(count); count += 1;
// 6 steps, 1 undo entry
// let x = 1; print(x); x += 1;
