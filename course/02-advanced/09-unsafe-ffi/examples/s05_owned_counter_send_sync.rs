// Lesson section 5: Send and Sync for pointer wrappers

use std::ptr::NonNull;

/// Owns a heap-allocated u64 through a raw pointer.
pub struct OwnedCounter {
    ptr: NonNull<u64>,
}

impl OwnedCounter {
    pub fn new() -> Self {
        let b = Box::new(0u64);
        Self { ptr: NonNull::from(Box::leak(b)) }
    }
    pub fn bump(&mut self) -> u64 {
        // SAFETY: we own the allocation uniquely; &mut self gives exclusive access.
        unsafe {
            *self.ptr.as_ptr() += 1;
            *self.ptr.as_ptr()
        }
    }
}

impl Drop for OwnedCounter {
    fn drop(&mut self) {
        // SAFETY: ptr came from Box::leak and is freed exactly once.
        drop(unsafe { Box::from_raw(self.ptr.as_ptr()) });
    }
}

// SAFETY: OwnedCounter uniquely owns its u64 (like Box<u64>), and u64 is Send,
// so moving the owner to another thread moves the only access path with it.
unsafe impl Send for OwnedCounter {}
// SAFETY: &OwnedCounter exposes no way to read or write the u64, so sharing is fine.
unsafe impl Sync for OwnedCounter {}

fn main() {
    let mut c = OwnedCounter::new();
    c.bump();
    let n = std::thread::spawn(move || c.bump()).join().unwrap();
    println!("{n}");
}

// expect-stdout:
// 2
