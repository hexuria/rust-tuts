// Lesson section 3: Commands as enums: data, not code
// Enum commands: inspect, serialize, compare, replay, invert.

#[derive(Debug, Clone, PartialEq)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String }, // stores the removed text, so it can be inverted
}

impl Edit {
    /// Build a Delete by reading the text it will remove.
    fn delete(doc: &str, at: usize, len: usize) -> Edit {
        Edit::Delete { at, text: doc[at..at + len].to_string() }
    }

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

    fn to_line(&self) -> String {
        match self {
            Edit::Insert { at, text } => format!("I {at} {text}"),
            Edit::Delete { at, text } => format!("D {at} {text}"),
        }
    }

    fn from_line(line: &str) -> Option<Edit> {
        let mut parts = line.splitn(3, ' ');
        let kind = parts.next()?;
        let at = parts.next()?.parse().ok()?;
        let text = parts.next()?.to_string();
        match kind {
            "I" => Some(Edit::Insert { at, text }),
            "D" => Some(Edit::Delete { at, text }),
            _ => None,
        }
    }
}

fn main() {
    let mut doc = String::new();
    let mut log: Vec<Edit> = Vec::new();

    let e1 = Edit::Insert { at: 0, text: "hello world".into() };
    e1.apply(&mut doc);
    log.push(e1);
    let e2 = Edit::delete(&doc, 5, 6); // remove " world"
    e2.apply(&mut doc);
    log.push(e2);
    let e3 = Edit::Insert { at: 5, text: ", rust".into() };
    e3.apply(&mut doc);
    log.push(e3);
    println!("{doc:?}");

    // 1. inspect: Debug for free
    println!("{:?}", log[1]);

    // 2. serialize and parse back
    let saved: Vec<String> = log.iter().map(Edit::to_line).collect();
    println!("{saved:?}");
    let loaded: Vec<Edit> = saved.iter().filter_map(|l| Edit::from_line(l)).collect();
    assert_eq!(loaded, log); // 3. compare

    // 4. replay onto a fresh document
    let mut replica = String::new();
    for e in &loaded {
        e.apply(&mut replica);
    }
    assert_eq!(replica, doc);

    // 5. undo everything with inverses, newest first
    for e in log.iter().rev() {
        e.inverse().apply(&mut doc);
    }
    println!("{doc:?} (inverse of inverse is identity: {})", log[0].inverse().inverse() == log[0]);
}

// expect-stdout:
// "hello, rust"
// Delete { at: 5, text: " world" }
// ["I 0 hello world", "D 5  world", "I 5 , rust"]
// "" (inverse of inverse is identity: true)
