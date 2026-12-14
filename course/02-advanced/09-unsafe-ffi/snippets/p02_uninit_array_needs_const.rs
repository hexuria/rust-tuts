// Primer: Arrays of MaybeUninit and inline const
// expect-error: E0277
use std::mem::MaybeUninit;

struct Slots<T, const N: usize> {
    data: [MaybeUninit<T>; N],
}

impl<T, const N: usize> Slots<T, N> {
    fn new() -> Self {
        // [expr; N] copies expr N times, so it needs MaybeUninit<T>: Copy.
        Self { data: [MaybeUninit::uninit(); N] }
    }
}

fn main() {
    let s: Slots<String, 2> = Slots::new();
    let _ = s.data.len();
}
