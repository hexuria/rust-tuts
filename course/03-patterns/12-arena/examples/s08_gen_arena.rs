// Lesson section 8: Stale handles and generational indices

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    index: u32,
    generation: u32,
}

struct Slot<T> {
    generation: u32,
    value: Option<T>,
}

pub struct GenArena<T> {
    slots: Vec<Slot<T>>,
    free: Vec<u32>,
}

impl<T> GenArena<T> {
    pub fn new() -> Self {
        GenArena { slots: Vec::new(), free: Vec::new() }
    }

    pub fn insert(&mut self, value: T) -> Key {
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index as usize];
            slot.value = Some(value);
            Key { index, generation: slot.generation }
        } else {
            let index = u32::try_from(self.slots.len()).expect("arena full");
            self.slots.push(Slot { generation: 0, value: Some(value) });
            Key { index, generation: 0 }
        }
    }

    pub fn get(&self, key: Key) -> Option<&T> {
        let slot = self.slots.get(key.index as usize)?;
        if slot.generation != key.generation {
            return None; // the slot has been reused since this key was made
        }
        slot.value.as_ref()
    }

    pub fn get_mut(&mut self, key: Key) -> Option<&mut T> {
        let slot = self.slots.get_mut(key.index as usize)?;
        if slot.generation != key.generation {
            return None;
        }
        slot.value.as_mut()
    }

    pub fn remove(&mut self, key: Key) -> Option<T> {
        let slot = self.slots.get_mut(key.index as usize)?;
        if slot.generation != key.generation {
            return None;
        }
        let value = slot.value.take()?;
        // Bump the generation so every outstanding key for this value goes stale.
        // A slot whose counter would wrap is retired instead of reused.
        if let Some(next) = slot.generation.checked_add(1) {
            slot.generation = next;
            self.free.push(key.index);
        }
        Some(value)
    }
}

fn main() {
    let mut sessions = GenArena::new();
    let alice = sessions.insert("alice");
    let bob = sessions.insert("bob");
    println!("{:?}", sessions.remove(alice));
    let carol = sessions.insert("carol");

    println!("alice {alice:?} -> {:?}", sessions.get(alice));
    println!("carol {carol:?} -> {:?}", sessions.get(carol));
    if let Some(name) = sessions.get_mut(bob) {
        *name = "robert";
    }
    println!("bob -> {:?}", sessions.get(bob));
    println!("remove alice again -> {:?}", sessions.remove(alice));
}

// expect-stdout:
// Some("alice")
// alice Key { index: 0, generation: 0 } -> None
// carol Key { index: 0, generation: 1 } -> Some("carol")
// bob -> Some("robert")
// remove alice again -> None
