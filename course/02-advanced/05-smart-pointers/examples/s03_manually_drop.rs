// Lesson section 3: Drop: exactly when destructors run

use std::mem::ManuallyDrop;
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0); }
}
fn main() {
    let mut m = ManuallyDrop::new(Noisy("manual"));
    println!("inner: {}", m.0); // Deref to Noisy
    // SAFETY: m is not used again after this call.
    unsafe { ManuallyDrop::drop(&mut m) };
    let _never = ManuallyDrop::new(Noisy("never"));
    let back: Noisy = ManuallyDrop::into_inner(ManuallyDrop::new(Noisy("into_inner")));
    println!("end of main");
    let _ = &back;
}

// expect-stdout:
// inner: manual
// drop manual
// end of main
// drop into_inner
