// Lesson section 2: The Rust fix: pass the receiver at execute time
// Commands own their arguments; the document is passed to execute and undo.

#[derive(Debug, Default)]
struct Document {
    text: String,
}

trait Command {
    fn execute(&mut self, doc: &mut Document);
    fn undo(&mut self, doc: &mut Document);
    fn name(&self) -> String;
}

struct Append(String);

impl Command for Append {
    fn execute(&mut self, doc: &mut Document) {
        doc.text.push_str(&self.0);
    }
    fn undo(&mut self, doc: &mut Document) {
        // only valid if nothing after us is still applied (LIFO order)
        debug_assert!(doc.text.ends_with(&self.0));
        let keep = doc.text.len() - self.0.len();
        doc.text.truncate(keep);
    }
    fn name(&self) -> String {
        format!("append {:?}", self.0)
    }
}

/// Deletes the last `n` chars. It only learns WHAT it removed when it runs,
/// so it records that in `self`: this is why `execute` takes `&mut self`.
struct DeleteLast {
    n: usize,
    removed: Option<String>,
}

impl DeleteLast {
    fn new(n: usize) -> Self {
        DeleteLast { n, removed: None }
    }
}

impl Command for DeleteLast {
    fn execute(&mut self, doc: &mut Document) {
        let start = match self.n {
            0 => doc.text.len(),
            n => doc.text.char_indices().rev().nth(n - 1).map_or(0, |(i, _)| i),
        };
        self.removed = Some(doc.text.split_off(start));
    }
    fn undo(&mut self, doc: &mut Document) {
        if let Some(s) = self.removed.take() {
            doc.text.push_str(&s);
        }
    }
    fn name(&self) -> String {
        format!("delete last {}", self.n)
    }
}

fn main() {
    let mut doc = Document::default();
    let script: Vec<Box<dyn Command>> = vec![
        Box::new(Append("hello".into())),
        Box::new(Append(" wörld".into())),
        Box::new(DeleteLast::new(3)),
    ];
    let mut done: Vec<Box<dyn Command>> = Vec::new();
    for mut cmd in script {
        cmd.execute(&mut doc);
        // the document is free between commands: read it, save it, render it
        println!("{:<22} -> {:?}", cmd.name(), doc.text);
        done.push(cmd);
    }
    while let Some(mut cmd) = done.pop() {
        cmd.undo(&mut doc);
        println!("{:<22} -> {:?}", format!("undo {}", cmd.name()), doc.text);
    }
}

// expect-stdout:
// append "hello"         -> "hello"
// append " wörld"        -> "hello wörld"
// delete last 3          -> "hello wö"
// undo delete last 3     -> "hello wörld"
// undo append " wörld"   -> "hello"
// undo append "hello"    -> ""
