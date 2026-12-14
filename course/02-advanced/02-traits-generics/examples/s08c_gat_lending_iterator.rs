// Lesson section 8: Const generics, GATs, marker traits and PhantomData

trait LendingIterator {
    type Item<'a>
    where
        Self: 'a;
    fn next(&mut self) -> Option<Self::Item<'_>>;
}

struct WindowsMut<'s, T> {
    slice: &'s mut [T],
    size: usize,
    start: usize,
}

impl<'s, T> LendingIterator for WindowsMut<'s, T> {
    type Item<'a>
        = &'a mut [T]
    where
        Self: 'a;

    fn next(&mut self) -> Option<&mut [T]> {
        let end = self.start + self.size;
        if end > self.slice.len() {
            return None;
        }
        let w = &mut self.slice[self.start..end];
        self.start += 1;
        Some(w)
    }
}

fn main() {
    let mut data = [1, 2, 3, 4];
    let mut it = WindowsMut { slice: &mut data, size: 2, start: 0 };
    while let Some(w) = it.next() {
        w[1] += w[0]; // overlapping mutable windows: a running sum
    }
    println!("{:?}", data); // [1, 3, 6, 10]
}

// expect-stdout:
// [1, 3, 6, 10]
