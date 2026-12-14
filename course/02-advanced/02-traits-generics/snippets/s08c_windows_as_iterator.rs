// Lesson section 8: Const generics, GATs, marker traits and PhantomData
// expect-error
// Overlapping mutable windows cannot be a plain `Iterator` with `Item = &'s mut [T]`.

struct WindowsMut<'s, T> {
    slice: &'s mut [T],
    size: usize,
    start: usize,
}

impl<'s, T> Iterator for WindowsMut<'s, T> {
    type Item = &'s mut [T];

    fn next(&mut self) -> Option<&'s mut [T]> {
        let end = self.start + self.size;
        if end > self.slice.len() {
            return None;
        }
        let w = &mut self.slice[self.start..end];
        self.start += 1;
        Some(w)
    }
}

fn main() {}
