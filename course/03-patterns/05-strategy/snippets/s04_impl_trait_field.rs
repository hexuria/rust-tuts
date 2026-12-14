// Lesson section 4: Closures as strategies
// expect-error: E0562

struct Service {
    backoff: impl Fn(u32) -> u64,
}
fn main() {}
