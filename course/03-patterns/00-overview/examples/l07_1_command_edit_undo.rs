// Overview lesson 7: Command and undo

#[derive(Debug)]
enum Edit { Insert { at: usize, text: String }, Delete { at: usize, len: usize } }

// Applies an edit and returns the edit that reverses it.
fn apply(doc: &mut String, e: Edit) -> Edit {
    match e {
        Edit::Insert { at, text } => {
            doc.insert_str(at, &text);
            Edit::Delete { at, len: text.len() }
        }
        Edit::Delete { at, len } => {
            let removed: String = doc.drain(at..at + len).collect();
            Edit::Insert { at, text: removed }
        }
    }
}

fn main() {
    let mut doc = String::new();
    let mut undo: Vec<Edit> = Vec::new();
    undo.push(apply(&mut doc, Edit::Insert { at: 0, text: "hello world".into() }));
    undo.push(apply(&mut doc, Edit::Delete { at: 5, len: 6 }));
    println!("{doc}"); // hello
    while let Some(inverse) = undo.pop() {
        apply(&mut doc, inverse);
        println!("{doc:?}"); // "hello world", then ""
    }
}

// expect-stdout:
// hello
// "hello world"
// ""
