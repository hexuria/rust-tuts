// Lesson section 8: Real-world shapes, and choosing
// Quiz: &str and String have different TypeIds.

use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Default)]
struct TypedBus { handlers: HashMap<TypeId, Vec<Box<dyn FnMut(&dyn Any)>>> }

impl TypedBus {
    fn on<E: 'static>(&mut self, mut f: impl FnMut(&E) + 'static) {
        let h = move |e: &dyn Any| f(e.downcast_ref::<E>().unwrap());
        self.handlers.entry(TypeId::of::<E>()).or_default().push(Box::new(h));
    }
    fn emit<E: 'static>(&mut self, e: E) -> usize {
        let Some(hs) = self.handlers.get_mut(&TypeId::of::<E>()) else { return 0 };
        for h in hs.iter_mut() { h(&e); }
        hs.len()
    }
}

fn main() {
    let mut bus = TypedBus::default();
    bus.on(|s: &String| println!("log: {s}"));
    println!("{}", bus.emit("disk full"));
}

// expect-stdout:
// 0
