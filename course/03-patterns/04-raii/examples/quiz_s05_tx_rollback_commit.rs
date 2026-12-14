// Lesson section 5: Writing your own guards

struct Tx<'a> {
    log: &'a mut Vec<String>,
    mark: usize,
    committed: bool,
}
impl<'a> Tx<'a> {
    fn begin(log: &'a mut Vec<String>) -> Tx<'a> {
        let mark = log.len();
        Tx { log, mark, committed: false }
    }
    fn push(&mut self, entry: &str) {
        self.log.push(entry.to_string());
    }
    fn commit(mut self) {
        self.committed = true;
    }
}
impl Drop for Tx<'_> {
    fn drop(&mut self) {
        if !self.committed {
            self.log.truncate(self.mark);
        }
    }
}

fn main() {
    let mut log = vec![String::from("init")];
    {
        let mut tx = Tx::begin(&mut log);
        tx.push("a");
        tx.push("b");
    }
    let mut tx = Tx::begin(&mut log);
    tx.push("c");
    tx.commit();
    println!("{log:?}");
}

// expect-stdout:
// ["init", "c"]
