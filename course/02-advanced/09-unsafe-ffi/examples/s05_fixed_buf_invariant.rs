// Lesson section 5: The invariant boundary: unsafe plus privacy

use std::mem::MaybeUninit;

/// A stack buffer of up to N values.
/// Invariant: slots [0, len) are initialised, slots [len, N) are not.
pub struct FixedBuf<T, const N: usize> {
    data: [MaybeUninit<T>; N],
    len: usize, // private: outside code cannot break the invariant
}

impl<T, const N: usize> FixedBuf<T, N> {
    pub fn new() -> Self {
        Self { data: [const { MaybeUninit::uninit() }; N], len: 0 }
    }

    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == N {
            return Err(value);
        }
        self.data[self.len].write(value);
        self.len += 1;
        Ok(())
    }

    pub fn as_slice(&self) -> &[T] {
        // SAFETY: the first len slots are initialised (type invariant), and
        // MaybeUninit<T> has the same layout as T.
        unsafe { std::slice::from_raw_parts(self.data.as_ptr().cast::<T>(), self.len) }
    }
}

impl<T, const N: usize> Drop for FixedBuf<T, N> {
    fn drop(&mut self) {
        for slot in &mut self.data[..self.len] {
            // SAFETY: slots below len are initialised and dropped exactly once here.
            unsafe { slot.assume_init_drop() };
        }
    }
}

fn main() {
    let mut b: FixedBuf<String, 2> = FixedBuf::new();
    b.push("a".into()).unwrap();
    b.push("b".into()).unwrap();
    assert_eq!(b.push("c".into()), Err("c".to_string()));
    println!("{:?}", b.as_slice());
}

// expect-stdout:
// ["a", "b"]
