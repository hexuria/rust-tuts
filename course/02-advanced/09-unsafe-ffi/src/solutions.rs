//! Reference solutions for the unsafe and FFI lesson exercises.

use std::any::Any;
use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::panic::{self, AssertUnwindSafe};
use std::ptr;

/// Exercise 1: swap through raw pointers.
pub fn swap_raw<T>(a: &mut T, b: &mut T) {
    let pa: *mut T = a;
    let pb: *mut T = b;
    // SAFETY: pa and pb come from two live &mut T, so both are valid, aligned,
    // initialised, and (because two &mut cannot alias) they do not overlap.
    // read() makes a bitwise copy; each value is written back exactly once,
    // so nothing is dropped twice or leaked.
    unsafe {
        let tmp = ptr::read(pa);
        ptr::write(pa, ptr::read(pb));
        ptr::write(pb, tmp);
    }
}

/// Exercise 2: two mutable elements of one slice.
pub fn get_two_mut<T>(v: &mut [T], i: usize, j: usize) -> (&mut T, &mut T) {
    assert!(i != j, "indices must differ");
    assert!(i < v.len() && j < v.len(), "index out of bounds");
    let p = v.as_mut_ptr();
    // SAFETY: both indices are in bounds, so p.add(i) and p.add(j) point to live
    // elements; i != j, so the two &mut T never overlap; both borrow from `v`,
    // so nothing else can reach the slice while they live.
    unsafe { (&mut *p.add(i), &mut *p.add(j)) }
}

/// Exercise 3: a fixed-capacity vector on the stack.
///
/// Invariant: `data[..len]` is initialised, `data[len..]` is not.
pub struct ArrayVec<T, const N: usize> {
    data: [MaybeUninit<T>; N],
    len: usize,
}

impl<T, const N: usize> ArrayVec<T, N> {
    /// An empty vector with room for `N` elements.
    pub fn new() -> Self {
        Self {
            data: [const { MaybeUninit::uninit() }; N],
            len: 0,
        }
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
        if self.len == N {
            return Err(value);
        }
        self.data[self.len].write(value);
        self.len += 1;
        Ok(())
    }

    /// Remove and return the last element.
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1; // shrink first: the slot is no longer owned by the vec
        // SAFETY: slot `len` was initialised (it was below the old len), and
        // after the decrement nothing else will read or drop it.
        Some(unsafe { self.data[self.len].assume_init_read() })
    }
}

impl<T, const N: usize> Default for ArrayVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const N: usize> Drop for ArrayVec<T, N> {
    fn drop(&mut self) {
        for slot in &mut self.data[..self.len] {
            // SAFETY: every slot below len is initialised; each is dropped once.
            unsafe { slot.assume_init_drop() };
        }
    }
}

/// The callback type of the C function `for_each_i32` (`visit_fn` in `c/geom.c`).
pub type VisitFn = extern "C" fn(value: i32, user: *mut c_void) -> i32;

/// A Rust stand-in for `for_each_i32` from `c/geom.c`, with the same C ABI.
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

struct State<F> {
    f: F,
    panic: Option<Box<dyn Any + Send>>,
}

extern "C" fn trampoline<F: FnMut(i32) -> bool>(value: i32, user: *mut c_void) -> i32 {
    // SAFETY: user is the &mut State<F> passed by for_each_until, with this exact F.
    let state = unsafe { &mut *user.cast::<State<F>>() };
    match panic::catch_unwind(AssertUnwindSafe(|| (state.f)(value))) {
        Ok(true) => 0,  // keep going
        Ok(false) => 1, // stop
        Err(payload) => {
            state.panic = Some(payload); // never unwind through the C frame
            1
        }
    }
}

/// Exercise 4: a Rust closure as a C callback.
pub fn for_each_until<F: FnMut(i32) -> bool>(data: &[i32], f: F) -> usize {
    let mut state = State { f, panic: None };
    // SAFETY: data is valid for data.len() reads; trampoline::<F> matches VisitFn
    // and only casts user back to State<F>; state outlives the call.
    let n = unsafe {
        for_each_i32(
            data.as_ptr(),
            data.len(),
            trampoline::<F>,
            (&raw mut state).cast(),
        )
    };
    if let Some(payload) = state.panic {
        panic::resume_unwind(payload); // re-raise on the Rust side
    }
    n
}
