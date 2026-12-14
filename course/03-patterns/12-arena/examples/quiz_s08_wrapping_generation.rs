// Lesson section 8: Stale handles and generational indices

#[derive(Clone, Copy)]
struct Key {
    index: usize,
    generation: u8, // deliberately tiny
}

struct Arena {
    slots: Vec<(u8, Option<u32>)>, // (generation, value)
}

impl Arena {
    fn insert(&mut self, v: u32) -> Key {
        let slot = &mut self.slots[0]; // one slot, reused every time
        slot.1 = Some(v);
        Key { index: 0, generation: slot.0 }
    }

    fn remove(&mut self, k: Key) {
        let slot = &mut self.slots[k.index];
        if slot.0 == k.generation {
            slot.1 = None;
            slot.0 = slot.0.wrapping_add(1);
        }
    }

    fn get(&self, k: Key) -> Option<u32> {
        let slot = self.slots[k.index];
        if slot.0 == k.generation { slot.1 } else { None }
    }
}

fn main() {
    let mut arena = Arena { slots: vec![(0, None)] };
    let first = arena.insert(0);
    let mut k = first;
    for round in 1..=256 {
        arena.remove(k);
        k = arena.insert(round);
    }
    println!("{:?} {:?}", arena.get(first), arena.get(k));
}

// expect-stdout:
// Some(256) Some(256)
