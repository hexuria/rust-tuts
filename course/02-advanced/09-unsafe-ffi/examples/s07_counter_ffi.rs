// Lesson section 7: Exposing Rust to C (the counter library, plus a Rust `main` that plays the C caller)

//! A Rust library exposed to C through an opaque handle.
use std::ffi::{CStr, c_char, c_void};

/// Opaque to C: C only ever sees a pointer to it.
pub struct Counter {
    name: String,
    total: i64,
}

#[repr(C)]
pub struct Stats {
    pub total: i64,
    pub name_len: usize,
}

#[repr(C)]
#[derive(Debug, PartialEq)]
pub enum Status {
    Ok = 0,
    NullArg = 1,
    BadUtf8 = 2,
}

/// Returns an owned handle (null on error); free it with counter_free.
///
/// # Safety
/// `name` must be null or a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_new(name: *const c_char) -> *mut Counter {
    if name.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: the caller promises name is a valid NUL-terminated string.
    let Ok(name) = unsafe { CStr::from_ptr(name) }.to_str() else {
        return std::ptr::null_mut();
    };
    Box::into_raw(Box::new(Counter { name: name.to_owned(), total: 0 }))
}

/// # Safety
/// `c` must be null or a live handle from counter_new, not used elsewhere during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_add(c: *mut Counter, by: i64) -> Status {
    // SAFETY: the caller passes null or a live handle from counter_new.
    let Some(c) = (unsafe { c.as_mut() }) else { return Status::NullArg };
    c.total += by;
    Status::Ok
}

/// # Safety
/// `c` must be null or a live handle; `out` must be null or valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_stats(c: *const Counter, out: *mut Stats) -> Status {
    // SAFETY: the caller passes null or a live handle, and null or a writable Stats.
    let (Some(c), false) = (unsafe { c.as_ref() }, out.is_null()) else {
        return Status::NullArg;
    };
    // SAFETY: out is non-null and the caller promises it is valid for writes.
    unsafe { out.write(Stats { total: c.total, name_len: c.name.len() }) };
    Status::Ok
}

/// Calls cb(user, total) once; shows a C callback plus opaque user data.
///
/// # Safety
/// `c` must be null or a live handle, and `user` must be what `cb` expects.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_report(
    c: *const Counter,
    cb: Option<extern "C" fn(user: *mut c_void, total: i64)>,
    user: *mut c_void,
) -> Status {
    // SAFETY: as in counter_stats.
    let (Some(c), Some(cb)) = (unsafe { c.as_ref() }, cb) else { return Status::NullArg };
    cb(user, c.total);
    Status::Ok
}

/// # Safety
/// `c` must be null or a live handle from counter_new; it is invalid afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_free(c: *mut Counter) {
    if !c.is_null() {
        // SAFETY: c came from Box::into_raw in counter_new and is freed exactly once.
        drop(unsafe { Box::from_raw(c) });
    }
}

// Added so the example runs without a C compiler: `main` plays the role of
// c/s7_counter_main.c and calls the exported functions through their C ABI.
// c/run.sh builds this same file as a static library for the real C program.
extern "C" fn on_total(user: *mut c_void, total: i64) {
    // SAFETY: user is the &mut i64 passed to counter_report below.
    unsafe { *user.cast::<i64>() = total * 10 };
}

fn main() {
    // SAFETY: each call gets null or the live handle `c`, valid out pointers,
    // and a user pointer that matches on_total; `c` is freed once, at the end.
    unsafe {
        let c = counter_new(c"clicks".as_ptr());
        counter_add(c, 3);
        counter_add(c, 4);
        let mut s = Stats { total: 0, name_len: 0 };
        counter_stats(c, &raw mut s);
        let mut seen: i64 = 0;
        counter_report(c, Some(on_total), (&raw mut seen).cast());
        let null = counter_add(std::ptr::null_mut(), 1);
        println!("total={} name_len={} seen={seen} null={}", s.total, s.name_len, null as i32);
        assert_eq!(counter_new(std::ptr::null()), std::ptr::null_mut());
        counter_free(c);
    }
}

// expect-stdout:
// total=7 name_len=6 seen=70 null=1
