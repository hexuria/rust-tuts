// expect-error: E0107
// Lesson section 8: Derive macros, and choosing the right tool
// What a derive that ignores generics would emit for a generic struct.

struct W<T> {
    inner: T,
}

impl W {
    fn describe(&self) -> String {
        String::new()
    }
}

fn main() {}
