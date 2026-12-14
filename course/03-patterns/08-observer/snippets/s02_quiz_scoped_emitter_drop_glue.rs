// Lesson section 2: Callback lists: Vec<Box<dyn FnMut>>
// Quiz: the scoped emitter's drop glue keeps the borrow alive: E0502.
// expect-error: E0502

struct Emitter<'a> {
    handlers: Vec<Box<dyn FnMut(u32) + 'a>>,
}

impl<'a> Emitter<'a> {
    fn new() -> Self {
        Emitter { handlers: Vec::new() }
    }
    fn on(&mut self, f: impl FnMut(u32) + 'a) {
        self.handlers.push(Box::new(f));
    }
    fn emit(&mut self, x: u32) {
        for h in &mut self.handlers {
            h(x);
        }
    }
}

fn main() {
    let mut total = 0;
    let mut e = Emitter::new();
    e.on(|x| total += x);
    e.emit(5);
    println!("{total}");
}
