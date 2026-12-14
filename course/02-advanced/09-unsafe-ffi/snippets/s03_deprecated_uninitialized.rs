// Lesson section 3: Uninitialised memory (`mem::uninitialized` is deprecated)
// expect-warning: use of deprecated function `std::mem::uninitialized`: use `mem::MaybeUninit` instead

fn main() {
    let c: u32 = unsafe { std::mem::uninitialized() };
    println!("{c}");
}
