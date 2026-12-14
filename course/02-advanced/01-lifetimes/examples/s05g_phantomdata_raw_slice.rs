// Lesson section 5: Variance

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

    fn get(&self, i: usize) -> Option<&'a T> {
        if i < self.len {
            // SAFETY: i is in bounds, and 'a ties us to the source slice.
            Some(unsafe { &*self.ptr.add(i) })
        } else {
            None
        }
    }
}

fn main() {
    let v = vec![10, 20, 30];
    let raw = RawSlice::new(&v);
    assert_eq!(raw.get(1), Some(&20));
    println!("{:?}", raw.get(2));
}

// expect-stdout:
// Some(30)
