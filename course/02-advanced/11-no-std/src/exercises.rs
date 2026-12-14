//! Exercises for lesson 11, no_std, core and alloc.
//!
//! Replace each `todo!()` and run `cargo test -p advanced-11-no-std`.
//! The reference solutions are in `src/solutions.rs`.
//!
//! This crate is `#![no_std]`: you can use `core` and `alloc`, but not `std`.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::fmt;
use core::sync::atomic::{AtomicUsize, Ordering};

/// Exercise 1 (warm-up): format a `u32` in decimal without allocating.
///
/// Write the digits of `n` to the start of `buf` and return them as a `&str`
/// that borrows from `buf`. Return `None` when `buf` is too short.
/// `u32_to_str(4096, &mut [0; 10])` gives `Some("4096")`.
/// Do not use `format!`, `write!` or `ToString`.
pub fn u32_to_str(n: u32, buf: &mut [u8]) -> Option<&str> {
    let _ = (n, buf);
    todo!("exercise 1: count the digits, then fill buf from the right")
}

/// Exercise 2 (easy): a fixed-capacity vector on the stack, with no unsafe.
///
/// Storing `[T; N]` (filled with `T::default()`) instead of `[MaybeUninit<T>; N]`
/// keeps the type safe, at the price of the `Copy + Default` bounds.
/// Invariant: `items[..len]` are the elements.
pub struct StackVec<T, const N: usize> {
    #[allow(dead_code)] // used once you implement the methods
    items: [T; N],
    len: usize,
}

impl<T: Copy + Default, const N: usize> StackVec<T, N> {
    /// An empty vector with room for `N` elements.
    pub fn new() -> Self {
        todo!("exercise 2: an array of T::default() and len 0")
    }

    /// Number of elements.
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
        todo!("exercise 2")
    }

    /// Remove and return the last element.
    pub fn pop(&mut self) -> Option<T> {
        todo!("exercise 2")
    }

    /// The elements, in push order.
    pub fn as_slice(&self) -> &[T] {
        todo!("exercise 2")
    }
}

impl<T: Copy + Default, const N: usize> Default for StackVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

/// Exercise 3 (medium): a string of at most `N` bytes that implements
/// `core::fmt::Write`, so `write!` can format into it without a heap.
///
/// `write_str` copies a chunk only if all of it fits; otherwise it copies
/// nothing and returns `Err(fmt::Error)`. That keeps `buf[..len]` valid UTF-8,
/// because only whole `&str` chunks are ever copied in.
pub struct FixedString<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> FixedString<N> {
    /// An empty string with room for `N` bytes.
    pub const fn new() -> Self {
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    /// Length in bytes.
    pub fn len(&self) -> usize {
        self.len
    }

    /// True when nothing has been written.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Forget the contents.
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// The text written so far.
    pub fn as_str(&self) -> &str {
        todo!("exercise 3: core::str::from_utf8 on the written bytes")
    }
}

impl<const N: usize> Default for FixedString<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> fmt::Write for FixedString<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let _ = (s, &mut self.buf);
        todo!("exercise 3: copy s in if it all fits, else return Err(fmt::Error)")
    }
}

/// Exercise 4 (harder): the `k` most frequent words, using `alloc` only.
///
/// Split on whitespace, trim ASCII punctuation from both ends of each word,
/// skip words that become empty, and compare words lowercased. Return
/// `(word, count)` pairs sorted by count (highest first), then by word
/// (alphabetical), at most `k` of them.
pub fn top_words(text: &str, k: usize) -> Vec<(String, usize)> {
    let _ = (text, k, BTreeMap::<String, usize>::new());
    todo!("exercise 4: count into a BTreeMap, then sort a Vec of pairs")
}

/// Exercise 5 (hard): a bump allocator over a fixed byte array.
///
/// `alloc` hands out the next free bytes of `memory`, aligned for the layout,
/// and returns a null pointer when they do not fit. `dealloc` does nothing:
/// a bump allocator only frees everything at once. It must be correct when
/// several threads allocate at the same time.
pub struct BumpArena<const N: usize> {
    memory: UnsafeCell<[u8; N]>,
    /// Offset of the first free byte in `memory`.
    next: AtomicUsize,
}

// SAFETY: the only state shared between threads is `next`, which is atomic.
// Every successful `alloc` claims a byte range of `memory` with a single
// compare-exchange, so no two callers ever receive overlapping memory.
unsafe impl<const N: usize> Sync for BumpArena<N> {}

impl<const N: usize> BumpArena<N> {
    /// An empty arena of `N` bytes.
    pub const fn new() -> Self {
        Self {
            memory: UnsafeCell::new([0; N]),
            next: AtomicUsize::new(0),
        }
    }

    /// Bytes claimed so far, including alignment padding.
    pub fn used(&self) -> usize {
        self.next.load(Ordering::Relaxed)
    }
}

impl<const N: usize> Default for BumpArena<N> {
    fn default() -> Self {
        Self::new()
    }
}

unsafe impl<const N: usize> GlobalAlloc for BumpArena<N> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = (layout, self.memory.get());
        todo!("exercise 5: align, check the end against N, claim with compare_exchange")
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // A bump allocator never frees a single block.
    }
}
