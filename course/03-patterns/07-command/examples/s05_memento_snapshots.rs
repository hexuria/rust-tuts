// Lesson section 5: Undo and redo stacks
// Memento: whole-state snapshots instead of inverses.

#[derive(Default)]
struct Snapshots {
    past: Vec<String>,
    future: Vec<String>,
}

impl Snapshots {
    fn change(&mut self, doc: &mut String, f: impl FnOnce(&mut String)) {
        self.past.push(doc.clone());
        self.future.clear();
        f(doc);
    }
    fn undo(&mut self, doc: &mut String) -> bool {
        let Some(prev) = self.past.pop() else { return false };
        self.future.push(std::mem::replace(doc, prev));
        true
    }
    fn redo(&mut self, doc: &mut String) -> bool {
        let Some(next) = self.future.pop() else { return false };
        self.past.push(std::mem::replace(doc, next));
        true
    }
    fn stored_bytes(&self) -> usize {
        self.past.iter().chain(&self.future).map(String::len).sum()
    }
}

fn main() {
    let mut doc = "x".repeat(10_000); // a 10 KB document
    let mut h = Snapshots::default();
    for _ in 0..1000 {
        h.change(&mut doc, |d| d.push('!')); // 1000 one-byte edits
    }
    println!("snapshots hold {} bytes for 1000 bytes of edits", h.stored_bytes());
    h.change(&mut doc, |d| {
        let mut lines: Vec<&str> = d.lines().collect();
        lines.sort();
        *d = lines.join("\n"); // no inverse needed
    });
    h.undo(&mut doc);
    h.redo(&mut doc);
    h.undo(&mut doc);
    println!("len after undo: {}", doc.len());
}

// expect-stdout:
// snapshots hold 10499500 bytes for 1000 bytes of edits
// len after undo: 11000
