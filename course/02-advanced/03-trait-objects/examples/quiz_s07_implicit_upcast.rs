// Lesson section 7: Upcasting and downcasting

trait Animal {
    fn name(&self) -> String;
}
trait Pet: Animal {}

struct Dog;
impl Animal for Dog { fn name(&self) -> String { "dog".into() } }
impl Pet for Dog {}

fn greet(a: &dyn Animal) -> String { format!("hi {}", a.name()) }

fn main() {
    let p: &dyn Pet = &Dog;
    println!("{}", greet(p));
}

// expect-stdout:
// hi dog
