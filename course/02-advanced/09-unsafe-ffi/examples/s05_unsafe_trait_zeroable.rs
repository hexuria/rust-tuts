// Lesson section 5: unsafe trait versus unsafe fn

/// # Safety
/// Implementors must be valid when every byte is zero.
pub unsafe trait Zeroable: Sized {
    fn zeroed() -> Self {
        // SAFETY: the trait's contract says all-zero bytes are a valid Self.
        unsafe { std::mem::zeroed() }
    }
}

// SAFETY: 0 is a valid u32.
unsafe impl Zeroable for u32 {}
// SAFETY: [0.0, 0.0] is a valid [f32; 2].
unsafe impl Zeroable for [f32; 2] {}

fn main() {
    let a = u32::zeroed();
    let b = <[f32; 2]>::zeroed();
    println!("{a} {b:?}");
}

// expect-stdout:
// 0 [0.0, 0.0]
