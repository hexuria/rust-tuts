// Lesson section 7: Upcasting and downcasting

use std::fmt::Debug;

trait Animal: Debug {
    fn name(&self) -> String;
}
trait Pet: Animal {
    fn owner(&self) -> String;
}

#[derive(Debug)]
struct Dog;
impl Animal for Dog { fn name(&self) -> String { "dog".into() } }
impl Pet for Dog { fn owner(&self) -> String { "sam".into() } }

fn describe(a: &dyn Animal) -> String { a.name() }

fn main() {
    let p: Box<dyn Pet> = Box::new(Dog);
    // supertrait methods are callable directly
    assert_eq!(p.name(), "dog");
    assert_eq!(p.owner(), "sam");
    // upcasting coercions (stable since Rust 1.86)
    let a: &dyn Animal = &*p;
    assert_eq!(describe(a), "dog");
    let d: &dyn Debug = &*p;
    assert_eq!(format!("{d:?}"), "Dog");
    let boxed_animal: Box<dyn Animal> = p;
    assert_eq!(boxed_animal.name(), "dog");
    println!("ok");
}

// expect-stdout:
// ok
