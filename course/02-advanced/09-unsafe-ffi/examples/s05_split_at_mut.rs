// Lesson section 5: Building safe abstractions (split_at_mut with raw pointers)

use std::slice;

pub fn split_at_mut<T>(v: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = v.len();
    let ptr = v.as_mut_ptr();
    assert!(mid <= len, "mid out of bounds");
    // SAFETY:
    // - ptr comes from a valid &mut [T] of length len, so [0, len) is valid.
    // - mid <= len, so [0, mid) and [mid, len) are in bounds and do not overlap.
    // - the two slices borrow from `v` (same lifetime), so nobody else can
    //   touch the elements while they live.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut a = [1, 2, 3, 4, 5];
    let (l, r) = split_at_mut(&mut a, 2);
    l[0] = 10;
    r[0] = 30;
    println!("{a:?}");
    let (e, all) = split_at_mut(&mut a, 0);
    assert!(e.is_empty() && all.len() == 5);
}

// expect-stdout:
// [10, 2, 30, 4, 5]
