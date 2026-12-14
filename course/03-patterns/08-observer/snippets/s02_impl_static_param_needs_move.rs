// Lesson section 2: Callback lists: Vec<Box<dyn FnMut>>
// With an `impl FnMut(u32) + 'static` parameter, a borrowing closure is E0373
// ("closure may outlive the current function"), with a suggestion to add `move`.
// expect-error: E0373

struct Emitter {
    handlers: Vec<Box<dyn FnMut(u32)>>,
}

impl Emitter {
    fn on(&mut self, f: impl FnMut(u32) + 'static) {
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
    let mut e = Emitter { handlers: Vec::new() };
    e.on(|x| total += x);
    e.emit(5);
}
