// Lesson section 2: Callback lists: Vec<Box<dyn FnMut>>
// Box<dyn FnMut> means + 'static: a borrowing closure is E0597.
// expect-error: E0597

struct Emitter {
    handlers: Vec<Box<dyn FnMut(u32)>>,
}

impl Emitter {
    fn on(&mut self, f: Box<dyn FnMut(u32)>) {
        self.handlers.push(f);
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
    e.on(Box::new(|x| total += x));
    e.emit(5);
}
