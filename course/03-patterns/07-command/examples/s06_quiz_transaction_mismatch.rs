// Lesson section 6: Macro commands and transactions
// Quiz: a failing third step rolls back the first two.
// Edit, EditError, try_apply and transact are copied from s06_transaction_rollback.rs; the README block shows only main.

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

// Edit, EditError, try_apply and transact exactly as in the block above
fn main() {
    let mut doc = String::from("abc");
    let steps = [
        Edit::Delete { at: 0, text: "a".into() },
        Edit::Insert { at: 2, text: "d".into() },
        Edit::Delete { at: 0, text: "x".into() },
    ];
    let r = transact(&mut doc, &steps);
    println!("{r:?} {doc}");
}

// expect-stdout:
// Err(Mismatch { at: 0 }) abc
