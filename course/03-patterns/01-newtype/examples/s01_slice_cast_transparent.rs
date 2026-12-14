// Lesson section 1: What a newtype is, and what it costs

#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
struct Meters(f64);

fn as_raw(xs: &[Meters]) -> &[f64] {
    // SAFETY: Meters is repr(transparent) over f64, so [Meters] and [f64]
    // have the same layout. Length and lifetime are carried over unchanged.
    unsafe { std::slice::from_raw_parts(xs.as_ptr().cast::<f64>(), xs.len()) }
}

fn main() {
    let legs = [Meters(1.5), Meters(2.0), Meters(0.5)];
    let raw = as_raw(&legs);
    println!("{raw:?}"); // [1.5, 2.0, 0.5]
    println!("{}", raw.iter().sum::<f64>()); // 4
}

// expect-stdout:
// [1.5, 2.0, 0.5]
// 4
