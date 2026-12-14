// Lesson section 3: Opting in and out (quiz: disjoint capture skips the wrapper)
// expect-error: E0277

struct SendPtr(*mut u8);
unsafe impl Send for SendPtr {}

fn main() {
    let mut byte = 0u8;
    let p = SendPtr(&mut byte);
    std::thread::spawn(move || {
        unsafe { *p.0 = 42 };
    })
    .join()
    .unwrap();
    println!("{byte}");
}
