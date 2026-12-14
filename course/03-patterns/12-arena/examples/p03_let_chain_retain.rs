// Primer: Before the exercises
// expect-stdout:
// [Some(1), None, Some(3), None, Some(5)] free [1, 3]
struct Arena<T> {
    slots: Vec<Option<T>>,
    free: Vec<usize>,
}

impl<T> Arena<T> {
    fn remove(&mut self, i: usize) -> Option<T> {
        let value = self.slots[i].take()?; // leaves None behind
        self.free.push(i);
        Some(value)
    }

    fn retain(&mut self, mut keep: impl FnMut(&mut T) -> bool) {
        for i in 0..self.slots.len() {
            // A let chain (edition 2024): the pattern must match AND the
            // condition must hold. `value` borrows `self.slots`, but that
            // borrow ends after `keep`, so `self.remove` is allowed.
            if let Some(value) = self.slots[i].as_mut()
                && !keep(value)
            {
                self.remove(i);
            }
        }
    }
}

fn main() {
    let mut a = Arena { slots: (1..=5).map(Some).collect(), free: Vec::new() };
    a.retain(|v| *v % 2 == 1);
    println!("{:?} free {:?}", a.slots, a.free); // [Some(1), None, Some(3), None, Some(5)] free [1, 3]
}
