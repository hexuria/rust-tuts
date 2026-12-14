// Lesson section 8: The limits of Drop
// expect-error: E0184

#[derive(Clone, Copy)]
struct Handle(u32);

impl Drop for Handle {
    fn drop(&mut self) {}
}

fn main() {}
