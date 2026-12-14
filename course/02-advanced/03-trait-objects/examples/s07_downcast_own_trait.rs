// Lesson section 7: Upcasting and downcasting

use std::any::Any;

// With upcasting, a trait with an Any supertrait can be downcast without an as_any helper.
trait Component: Any {
    fn tick(&mut self);
}

struct Health(u32);
impl Component for Health { fn tick(&mut self) { self.0 -= 1; } }
struct Position(i32);
impl Component for Position { fn tick(&mut self) { self.0 += 1; } }

fn main() {
    let mut parts: Vec<Box<dyn Component>> = vec![Box::new(Health(10)), Box::new(Position(0))];
    for p in parts.iter_mut() { p.tick(); }

    let first: &dyn Any = &*parts[0];   // upcast dyn Component to dyn Any
    assert_eq!(first.downcast_ref::<Health>().map(|h| h.0), Some(9));

    let second: &mut dyn Any = &mut *parts[1];
    if let Some(pos) = second.downcast_mut::<Position>() { pos.0 = 100; }

    let owned: Box<dyn Any> = parts.pop().unwrap();
    let pos = owned.downcast::<Position>().unwrap();
    assert_eq!(pos.0, 100);
    println!("ok");
}

// expect-stdout:
// ok
