//! Exercises for the unsafe and FFI lesson (Section 8 of `README.md`).
//!
//! Replace each `todo!()` with your solution, then run
//! `cargo test -p advanced-09-unsafe-ffi`.
//! Reference solutions: `src/solutions.rs`
//! (`cargo test -p advanced-09-unsafe-ffi --features solutions`).

use std::ffi::c_void;
use std::mem::MaybeUninit;

/// Exercise 1 (Level 1): swap through raw pointers.
///
/// Swap the values behind `a` and `b` without `std::mem::swap` or `ptr::swap`:
/// use `std::ptr::read` and `std::ptr::write` on the two raw pointers. It must work
/// for types with destructors, such as `String`, without double drops or leaks.
/// Write the `SAFETY` comment.
pub fn swap_raw<T>(a: &mut T, b: &mut T) {
    let pa: *mut T = a;
    let pb: *mut T = b;
    let _ = (pa, pb);
    todo!("Exercise 1: swap through pa and pb with std::ptr::read / std::ptr::write")
}

/// Exercise 2 (Level 2): two mutable elements of one slice.
///
/// Return mutable references to `v[i]` and `v[j]`, in that order, using a raw
/// pointer (not `split_at_mut` or `get_disjoint_mut`).
///
/// # Panics
/// Panics (never UB) if `i == j` or either index is out of bounds.
pub fn get_two_mut<T>(v: &mut [T], i: usize, j: usize) -> (&mut T, &mut T) {
    let _ = (v, i, j);
    todo!("Exercise 2: assert the preconditions, then build two &mut from a raw pointer")
}

/// Exercise 3 (Level 3): a fixed-capacity vector on the stack.
///
/// Backed by `[MaybeUninit<T>; N]`. Finish `new`, `push` (returning `Err(value)`
/// when full), `pop` (last in, first out), and add an `impl Drop` that drops only
/// the initialised elements, each exactly once.
///
/// Invariant: `data[..len]` is initialised, `data[len..]` is not.
pub struct ArrayVec<T, const N: usize> {
    #[allow(dead_code)] // used once you implement the methods
    data: [MaybeUninit<T>; N],
    len: usize,
}

impl<T, const N: usize> ArrayVec<T, N> {
    /// An empty vector with room for `N` elements.
    pub fn new() -> Self {
        todo!("Exercise 3: an array of uninitialised slots and len 0")
    }

    /// Number of initialised elements.
    pub fn len(&self) -> usize {
        self.len
    }

    /// True when there are no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Append `value`, or give it back as `Err(value)` when the vector is full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        let _ = value;
        todo!("Exercise 3: write into the next slot")
    }

    /// Remove and return the last element.
    pub fn pop(&mut self) -> Option<T> {
        todo!("Exercise 3: shrink len first, then move the value out")
    }
}

impl<T, const N: usize> Default for ArrayVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

// Exercise 3: add `impl<T, const N: usize> Drop for ArrayVec<T, N>` here.

/// The callback type of the C function `for_each_i32` (`visit_fn` in `c/geom.c`).
pub type VisitFn = extern "C" fn(value: i32, user: *mut c_void) -> i32;

/// A Rust stand-in for `for_each_i32` from `c/geom.c`, with the same C ABI, so that
/// this exercise runs without a C compiler. Calls `f(data[i], user)` for each element
/// until it returns nonzero, and returns how many calls returned 0.
///
/// # Safety
/// `data` must be valid for `len` reads, and `user` must be what `f` expects.
pub unsafe extern "C" fn for_each_i32(
    data: *const i32,
    len: usize,
    f: VisitFn,
    user: *mut c_void,
) -> usize {
    let mut ok = 0;
    for i in 0..len {
        // SAFETY: the caller promises data is valid for len reads.
        if f(unsafe { *data.add(i) }, user) != 0 {
            break;
        }
        ok += 1;
    }
    ok
}

/// Exercise 4 (Level 4): a Rust closure as a C callback.
///
/// Call `f` on each element of `data` through [`for_each_i32`] until it returns
/// `false`; return how many calls returned `true`. A panic inside `f` must not
/// unwind through the `extern "C"` frame, yet must still reach the caller with
/// its original payload.
pub fn for_each_until<F: FnMut(i32) -> bool>(data: &[i32], f: F) -> usize {
    let _ = (data, f);
    todo!("Exercise 4: a generic extern \"C\" trampoline plus catch_unwind / resume_unwind")
}
