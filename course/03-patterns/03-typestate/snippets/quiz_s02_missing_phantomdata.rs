// Lesson section 2: Separate types per state vs one generic type with markers
// expect-error: E0392

struct Open;

struct Conn<S> {
    addr: String,
}

fn main() {}
