// Primer: Before the exercises
// expect-stdout:
// [0, 2]
// [(0, 'a'), (2, 'c')]
// ['a']
// [2, 4, 6]
struct Slots<T> {
    slots: Vec<Option<T>>,
}

impl<T> Slots<T> {
    // Borrows `self`, yet the return type names no lifetime: in edition 2024
    // an `impl Trait` return type captures the lifetimes in scope by itself.
    fn live(&self) -> impl Iterator<Item = usize> {
        self.slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.is_some())
            .map(|(i, _)| i)
    }

    // `?` inside a closure that returns Option skips the empty slots.
    fn pairs(&self) -> impl Iterator<Item = (usize, &T)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| Some((i, s.as_ref()?)))
    }
}

fn main() {
    let s = Slots { slots: vec![Some('a'), None, Some('c')] };
    println!("{:?}", s.live().collect::<Vec<_>>()); // [0, 2]
    println!("{:?}", s.pairs().collect::<Vec<_>>()); // [(0, 'a'), (2, 'c')]

    // An Option is an iterator of zero or one items, so `extend` takes it.
    let mut out: Vec<&char> = Vec::new();
    out.extend(s.slots[0].as_ref());
    out.extend(s.slots[1].as_ref());
    println!("{out:?}"); // ['a']

    // iter::from_fn builds an iterator from a closure that returns Option.
    let mut n = 0;
    let evens: Vec<u32> = std::iter::from_fn(|| {
        n += 2;
        (n <= 6).then_some(n)
    })
    .collect();
    println!("{evens:?}"); // [2, 4, 6]
}
