// Overview section 9: Unsafe Rust and FFI (exercise solution)

fn swap_raw(a: &mut i32, b: &mut i32) {
    let pa: *mut i32 = a;
    let pb: *mut i32 = b;
    // SAFETY: both pointers come from live, distinct &mut, so they are
    // valid, aligned and do not alias.
    unsafe {
        let tmp = *pa;
        *pa = *pb;
        *pb = tmp;
    }
}
fn main() {
    let (mut x, mut y) = (1, 2);
    swap_raw(&mut x, &mut y);
    assert_eq!((x, y), (2, 1));
    println!("ok");
}

// expect-stdout:
// ok
