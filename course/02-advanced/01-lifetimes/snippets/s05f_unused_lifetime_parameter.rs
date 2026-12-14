// Lesson section 5: Variance
// expect-error: E0392

struct RawSlice<'a, T> {
    ptr: *const T,
    len: usize,
}
