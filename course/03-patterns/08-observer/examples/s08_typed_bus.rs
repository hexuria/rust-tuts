// Lesson section 8: Real-world shapes, and choosing
// An event bus keyed by TypeId.
// Deterministic: the HashMap is only looked up by key, never iterated.

use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Default)]
struct TypedBus {
    handlers: HashMap<TypeId, Vec<Box<dyn FnMut(&dyn Any)>>>,
}

impl TypedBus {
    fn on<E: 'static>(&mut self, mut f: impl FnMut(&E) + 'static) {
        self.handlers
            .entry(TypeId::of::<E>())
            .or_default()
            .push(Box::new(move |e: &dyn Any| f(e.downcast_ref::<E>().unwrap())));
    }
    /// Returns how many handlers received the event.
    fn emit<E: 'static>(&mut self, e: E) -> usize {
        match self.handlers.get_mut(&TypeId::of::<E>()) {
            Some(hs) => {
                for h in hs.iter_mut() {
                    h(&e);
                }
                hs.len()
            }
            None => 0,
        }
    }
}

struct UserCreated(String);
struct OrderShipped(u32);

fn main() {
    let mut bus = TypedBus::default();
    bus.on(|e: &UserCreated| println!("welcome, {}", e.0));
    bus.on(|e: &OrderShipped| println!("order {} shipped", e.0));
    bus.on(|e: &OrderShipped| println!("analytics: order {}", e.0));

    println!("{}", bus.emit(UserCreated("ana".into())));
    println!("{}", bus.emit(OrderShipped(42)));
}

// expect-stdout:
// welcome, ana
// 1
// order 42 shipped
// analytics: order 42
// 2
