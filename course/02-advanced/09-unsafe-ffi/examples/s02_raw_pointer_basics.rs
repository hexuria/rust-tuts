// Lesson section 2: Raw pointers

use std::ptr::{self, NonNull};

fn main() {
    let mut x = 10_i32;

    // Creating raw pointers is safe.
    let p: *mut i32 = &raw mut x;
    let q: *mut i32 = p; // a copy: same address, same permission
    let r: *const i32 = p.cast_const();
    let null: *const i32 = ptr::null();
    let addr = 0x1234usize as *const i32; // safe to create, never safe to deref
    let y = 3_i32;
    let py = &y as *const i32; // the older `as` cast spelling

    assert!(null.is_null());
    assert!(!r.is_null());
    let _ = addr;

    // Dereferencing needs unsafe. Several raw pointers to one place are fine,
    // as long as no & or &mut to x is used while they are in play.
    // SAFETY: p, q, r and py point to live, aligned, initialised locals.
    unsafe {
        *p += 1;
        *q += 1;
        println!("{} {}", *r, *py);
    }

    // Pointer arithmetic: add counts in elements, not bytes.
    let arr = [10_u16, 20, 30, 40];
    let base = arr.as_ptr();
    // SAFETY: base.add(2) stays inside arr.
    let third = unsafe { *base.add(2) };
    println!("{third}");
    // Computing an out-of-bounds address is safe with wrapping_add (never deref it).
    let far = base.wrapping_add(100);
    let _ = far;

    // NonNull: a non-null *mut T, covariant in T, and it gives Option a niche.
    let mut z = 5_u8;
    let nn = NonNull::from(&mut z);
    // SAFETY: nn points to z, live and not otherwise borrowed here.
    unsafe { *nn.as_ptr() = 6 };
    println!("{z}");
    assert!(NonNull::new(ptr::null_mut::<u8>()).is_none());
}

// expect-stdout:
// 12 3
// 30
// 6
