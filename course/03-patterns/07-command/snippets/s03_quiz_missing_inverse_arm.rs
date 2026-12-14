// Lesson section 3: Commands as enums: data, not code
// Quiz: a new variant without an inverse arm is E0004.
// expect-error: E0004

#[derive(Debug, Clone, PartialEq)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String },
    Replace { at: usize, old: String, new: String },
}

impl Edit {
    fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete { at: *at, text: text.clone() },
            Edit::Delete { at, text } => Edit::Insert { at: *at, text: text.clone() },
        }
    }
}

fn main() {
    let e = Edit::Insert { at: 0, text: "x".into() };
    println!("{:?}", e.inverse());
}
