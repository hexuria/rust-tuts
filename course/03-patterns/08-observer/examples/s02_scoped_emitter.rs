// Lesson section 2: Callback lists: Vec<Box<dyn FnMut>>
// A scoped emitter: Box<dyn FnMut(u32) + 'a>.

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
    let mut seen = Vec::new();
    {
        let mut e = Emitter::new();
        e.on(|x| total += x);
        e.on(|x| seen.push(x));
        e.emit(5);
        e.emit(7);
    } // e is dropped here, which ends the borrows of total and seen
    println!("{total} {seen:?}"); // 12 [5, 7]
}

// expect-stdout:
// 12 [5, 7]
