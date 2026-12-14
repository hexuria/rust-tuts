// Lesson section 7: Deleting nodes

struct Pool<T> {
    slots: Vec<Option<T>>,
    free: Vec<usize>, // indices of empty slots, reused first
}

impl<T> Pool<T> {
    fn insert(&mut self, value: T) -> usize {
        match self.free.pop() {
            Some(i) => {
                self.slots[i] = Some(value);
                i
            }
            None => {
                self.slots.push(Some(value));
                self.slots.len() - 1
            }
        }
    }

    fn remove(&mut self, i: usize) -> Option<T> {
        let value = self.slots.get_mut(i)?.take()?;
        self.free.push(i);
        Some(value)
    }

    fn get(&self, i: usize) -> Option<&T> {
        self.slots.get(i)?.as_ref()
    }
}

fn main() {
    let mut sessions = Pool { slots: Vec::new(), free: Vec::new() };
    let alice = sessions.insert("alice");
    let _bob = sessions.insert("bob");
    sessions.remove(alice);
    let carol = sessions.insert("carol"); // reuses alice's slot
    println!("carol got slot {carol}, slots used: {}", sessions.slots.len());
    // The old handle still "works", and that is the bug:
    println!("alice's handle reads {:?}", sessions.get(alice));
}

// expect-stdout:
// carol got slot 0, slots used: 2
// alice's handle reads Some("carol")
