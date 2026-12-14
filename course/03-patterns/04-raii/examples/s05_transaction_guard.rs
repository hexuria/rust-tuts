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
    } // self dropped here, with committed == true
}

impl Drop for Tx<'_> {
    fn drop(&mut self) {
        if !self.committed {
            self.log.truncate(self.mark);
            println!("rolled back to {}", self.mark);
        }
    }
}

fn transfer(log: &mut Vec<String>, amount: i32) -> Result<(), String> {
    let mut tx = Tx::begin(log);
    tx.push("debit");
    if amount > 100 {
        return Err(format!("limit exceeded: {amount}")); // tx dropped: rollback
    }
    tx.push("credit");
    tx.commit();
    Ok(())
}

fn main() {
    let mut log = Vec::new();
    println!("{:?}", transfer(&mut log, 50));
    println!("{:?}", transfer(&mut log, 500));
    println!("{log:?}");
}

// expect-stdout:
// Ok(())
// rolled back to 2
// Err("limit exceeded: 500")
// ["debit", "credit"]
