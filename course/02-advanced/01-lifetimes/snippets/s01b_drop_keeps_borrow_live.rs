// Lesson section 1: Lifetimes are constraints, not durations
// expect-error: E0502

struct Guard<'a>(&'a mut i32);

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        *self.0 += 1;
    }
}

fn main() {
    let mut x = 0;
    let _g = Guard(&mut x);
    println!("{x}"); // error: _g's drop at the end of main still uses the &mut
}
