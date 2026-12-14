// Lesson section 5: Writing your own guards
// expect-error: E0509

struct Tx {
    pending: Vec<String>,
}

impl Drop for Tx {
    fn drop(&mut self) {
        println!("discarding {} entries", self.pending.len());
    }
}

impl Tx {
    fn commit(self) -> Vec<String> {
        let Tx { pending } = self;
        pending
    }
}

fn main() {
    let tx = Tx { pending: vec!["a".into()] };
    println!("{:?}", tx.commit());
}
