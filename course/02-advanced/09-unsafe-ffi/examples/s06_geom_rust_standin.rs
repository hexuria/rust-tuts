// Lesson section 6: Linking your own C code (runnable without a C compiler)
// The `main` and the extern block are the same as in c/s6_link.rs. Instead of
// linking libgeom.a, the module `c_side` defines the two C functions in Rust with
// the same C ABI and symbol names, so the declarations below resolve to them.

use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

type VisitFn = extern "C" fn(value: i32, user: *mut c_void) -> i32;

unsafe extern "C" {
    safe fn point_dist2(a: Point, b: Point) -> f64;
    fn for_each_i32(data: *const i32, len: usize, f: VisitFn, user: *mut c_void) -> usize;
}

/// Rust versions of the functions in c/geom.c.
mod c_side {
    use super::{Point, VisitFn};
    use std::ffi::c_void;

    #[unsafe(no_mangle)]
    pub extern "C" fn point_dist2(a: Point, b: Point) -> f64 {
        let (dx, dy) = (a.x - b.x, a.y - b.y);
        dx * dx + dy * dy
    }

    /// # Safety
    /// `data` must be valid for `len` reads, and `user` must be what `f` expects.
    #[unsafe(no_mangle)]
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
}

struct Totals {
    sum: i64,
    limit: i64,
}

extern "C" fn add_until(value: i32, user: *mut c_void) -> i32 {
    // SAFETY: `user` is the &mut Totals we passed below, alive for the whole call.
    let t = unsafe { &mut *user.cast::<Totals>() };
    if t.sum + value as i64 > t.limit {
        return 1; // stop
    }
    t.sum += value as i64;
    0
}

fn main() {
    let d = point_dist2(Point { x: 0.0, y: 0.0 }, Point { x: 3.0, y: 4.0 });
    println!("{d}");

    let data = [5, 10, 20, 40];
    let mut totals = Totals { sum: 0, limit: 30 };
    // SAFETY: data is valid for len reads; add_until matches the C signature;
    // the user pointer is a live &mut Totals that nothing else touches during the call.
    let visited = unsafe {
        for_each_i32(data.as_ptr(), data.len(), add_until, (&raw mut totals).cast())
    };
    println!("{visited} {}", totals.sum);
}

// expect-stdout:
// 25
// 2 15
