// Lesson section 2: Generic strategies: static dispatch, defaults, zero-sized types
// expect-error: E0308

struct NoDiscount;
struct Percent(u64);
struct Checkout<D> { discount: D }

fn main() {
    let mut c = Checkout { discount: NoDiscount };
    c = Checkout { discount: Percent(10) };
    let _ = c.discount;
}
