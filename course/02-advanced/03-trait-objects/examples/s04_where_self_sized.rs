// Lesson section 4: Dyn compatibility

use std::fmt::Debug;

trait Visitor {
    fn name(&self) -> String;

    // Opted out of the vtable: callable on concrete types only.
    fn visit<T: Debug>(&self, item: T) -> String
    where
        Self: Sized,
    {
        format!("{} saw {item:?}", self.name())
    }

    fn duplicate(&self) -> Self
    where
        Self: Sized;

    fn new_default() -> Self
    where
        Self: Sized;
}

#[derive(Clone)]
struct Printer;
impl Visitor for Printer {
    fn name(&self) -> String { "printer".into() }
    fn duplicate(&self) -> Self { self.clone() }
    fn new_default() -> Self { Printer }
}

fn main() {
    let p = Printer::new_default();
    assert_eq!(p.visit(5), "printer saw 5");
    let _p2 = p.duplicate();
    let d: &dyn Visitor = &p;
    assert_eq!(d.name(), "printer");
    println!("ok");
}

// expect-stdout:
// ok
