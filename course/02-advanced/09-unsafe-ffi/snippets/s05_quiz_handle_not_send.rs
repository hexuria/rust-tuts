// Lesson section 5: Send and Sync for pointer wrappers (quiz)
// expect-error: E0277

struct Handle {
    ptr: *mut u8,
}

fn main() {
    let h = Handle { ptr: std::ptr::null_mut() };
    std::thread::spawn(move || {
        let h = h;
        println!("{:?}", h.ptr);
    });
}
