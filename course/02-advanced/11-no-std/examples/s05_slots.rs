// Lesson section 5: fixed capacity with const generics
// A fixed-size pool: up to N values, no heap, no unsafe.
struct Slots<T, const N: usize> {
    items: [Option<T>; N],
}

impl<T, const N: usize> Slots<T, N> {
    fn new() -> Self {
        // [None; N] would need T: Copy; an inline const block works for any T.
        Slots { items: [const { None }; N] }
    }

    /// Store `value` in the first free slot and return its index,
    /// or give the value back when every slot is taken.
    fn insert(&mut self, value: T) -> Result<usize, T> {
        match self.items.iter().position(|slot| slot.is_none()) {
            Some(i) => {
                self.items[i] = Some(value);
                Ok(i)
            }
            None => Err(value),
        }
    }

    fn remove(&mut self, index: usize) -> Option<T> {
        self.items.get_mut(index)?.take()
    }
}

fn main() {
    let mut tasks: Slots<String, 2> = Slots::new();
    println!("{:?}", tasks.insert("blink led".to_string()));
    println!("{:?}", tasks.insert("read sensor".to_string()));
    println!("{:?}", tasks.insert("send report".to_string())); // full: value comes back
    println!("{:?}", tasks.remove(0));
    println!("{:?}", tasks.insert("send report".to_string())); // reuses slot 0
    println!("{} bytes", std::mem::size_of::<Slots<u32, 4>>());
}

// expect-stdout:
// Ok(0)
// Ok(1)
// Err("send report")
// Some("blink led")
// Ok(0)
// 32 bytes
