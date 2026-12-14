// expect-error: E0184
// Lesson section 3: pitfall. rustc: the trait `Copy` cannot be implemented for this type;
// the type has a destructor

#[derive(Clone, Copy)]
struct Handle(u32);

impl Drop for Handle {
    fn drop(&mut self) {}
}
