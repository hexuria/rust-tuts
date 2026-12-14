// Lesson section 2 pitfall: calling a &mut self method while iterating over &self.items
// expect-error: E0502

struct Tally { items: Vec<u32>, count: u32 }

impl Tally {
    fn bump(&mut self) { self.count += 1; }
    fn count_all(&mut self) {
        for _item in &self.items {
            self.bump();
        }
    }
}

fn main() {
    let mut t = Tally { items: vec![1, 2], count: 0 };
    t.count_all();
}
