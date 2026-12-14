// Lesson section 6: Linking your own C code. Build and run with c/run.sh (needs a C compiler).

use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

type VisitFn = extern "C" fn(value: i32, user: *mut c_void) -> i32;

#[link(name = "geom", kind = "static")]
unsafe extern "C" {
    safe fn point_dist2(a: Point, b: Point) -> f64;
    fn for_each_i32(data: *const i32, len: usize, f: VisitFn, user: *mut c_void) -> usize;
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
