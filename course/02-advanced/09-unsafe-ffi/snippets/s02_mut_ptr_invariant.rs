// Lesson section 2: Raw pointers (`*const T` is covariant, `*mut T` is invariant)
// expect-error
// The first function compiles; the second fails with "lifetime may not live long enough".

fn shorten_const<'a>(p: *const &'static str) -> *const &'a str {
    p
}

fn shorten_mut<'a>(p: *mut &'static str) -> *mut &'a str {
    p
}

fn main() {
    let _ = (shorten_const, shorten_mut);
}
