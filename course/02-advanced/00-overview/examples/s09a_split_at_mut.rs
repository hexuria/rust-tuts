// Overview section 9: Unsafe Rust and FFI

fn split_at_mut<T>(v: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = v.len();
    assert!(mid <= len);
    let p = v.as_mut_ptr();
    // SAFETY: p is valid for len elements, and the two ranges
    // [0, mid) and [mid, len) do not overlap, so the two &mut never alias.
    unsafe {
        (
            std::slice::from_raw_parts_mut(p, mid),
            std::slice::from_raw_parts_mut(p.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut nums = [1, 2, 3, 4, 5];
    let (a, b) = split_at_mut(&mut nums, 2);
    a[0] = 10;
    b[0] = 30;
    println!("{nums:?}"); // [10, 2, 30, 4, 5]
}

// expect-stdout:
// [10, 2, 30, 4, 5]
