// Lesson section 6: Macro commands and transactions
// All-or-nothing transactions with reverse rollback.

#[derive(Debug, Clone, PartialEq)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String },
}

#[derive(Debug, PartialEq)]
enum EditError {
    OutOfRange { at: usize, len: usize },
    Mismatch { at: usize },
}

impl Edit {
    fn try_apply(&self, doc: &mut String) -> Result<(), EditError> {
        match self {
            Edit::Insert { at, text } => {
                if !doc.is_char_boundary(*at) {
                    return Err(EditError::OutOfRange { at: *at, len: doc.len() });
                }
                doc.insert_str(*at, text);
            }
            Edit::Delete { at, text } => {
                let end = *at + text.len();
                match doc.get(*at..end) {
                    None => return Err(EditError::OutOfRange { at: *at, len: doc.len() }),
                    Some(found) if found != text => return Err(EditError::Mismatch { at: *at }),
                    Some(_) => doc.replace_range(*at..end, ""),
                }
            }
        }
        Ok(())
    }
    fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete { at: *at, text: text.clone() },
            Edit::Delete { at, text } => Edit::Insert { at: *at, text: text.clone() },
        }
    }
}

fn transact(doc: &mut String, steps: &[Edit]) -> Result<(), EditError> {
    for (i, step) in steps.iter().enumerate() {
        if let Err(e) = step.try_apply(doc) {
            for done in steps[..i].iter().rev() {
                done.inverse().try_apply(doc).expect("inverse of an applied edit cannot fail");
            }
            return Err(e);
        }
    }
    Ok(())
}

fn main() {
    let mut doc = String::from("hello");
    let ok = [
        Edit::Insert { at: 5, text: " world".into() },
        Edit::Delete { at: 0, text: "h".into() },
        Edit::Insert { at: 0, text: "H".into() },
    ];
    println!("{:?} {doc:?}", transact(&mut doc, &ok));

    let bad = [
        Edit::Insert { at: 0, text: ">> ".into() },
        Edit::Delete { at: 3, text: "Hello".into() },
        Edit::Insert { at: 99, text: "!".into() }, // fails
    ];
    println!("{:?} {doc:?}", transact(&mut doc, &bad));
}

// expect-stdout:
// Ok(()) "Hello world"
// Err(OutOfRange { at: 99, len: 9 }) "Hello world"
