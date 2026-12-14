// Lesson section 5: Variance (quiz)
// expect-error: E0505

use std::marker::PhantomData;

struct RawSlice<'a, T> {
    ptr: *const T,
    len: usize,
    _borrow: PhantomData<&'a T>,
}

impl<'a, T> RawSlice<'a, T> {
    fn new(s: &'a [T]) -> Self {
        RawSlice { ptr: s.as_ptr(), len: s.len(), _borrow: PhantomData }
    }
    fn first(&self) -> Option<&'a T> {
        if self.len > 0 { Some(unsafe { &*self.ptr }) } else { None }
    }
}

fn main() {
    let v = vec![1, 2, 3];
    let raw = RawSlice::new(&v);
    drop(v);
    println!("{:?}", raw.first());
}
