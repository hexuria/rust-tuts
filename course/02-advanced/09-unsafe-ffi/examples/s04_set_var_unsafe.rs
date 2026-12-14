// Lesson section 4: std::env::set_var and remove_var are unsafe

fn main() {
    // SAFETY: no other threads exist yet, so nothing reads the environment concurrently.
    unsafe { std::env::set_var("MODE", "fast") };
    println!("{}", std::env::var("MODE").unwrap());
}

// expect-stdout:
// fast
