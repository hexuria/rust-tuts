// Lesson section 9: Typed arenas that hand out references
// expect-error: E0499

struct Arena<T> {
    items: Vec<T>,
}

impl<T> Arena<T> {
    fn alloc(&mut self, value: T) -> &T {
        self.items.push(value);
        self.items.last().unwrap()
    }
}

fn main() {
    let mut arena = Arena { items: Vec::new() };
    let a = arena.alloc(1);
    let b = arena.alloc(2);
    println!("{a} {b}");
}
