// Lesson section 4: Dyn compatibility
// expect-error

use std::fmt::Debug;
trait Visitor {
    fn name(&self) -> String;
    fn visit<T: Debug>(&self, item: T) -> String where Self: Sized {
        format!("{} saw {item:?}", self.name())
    }
}
struct Printer;
impl Visitor for Printer { fn name(&self) -> String { "printer".into() } }
fn main() {
    let d: &dyn Visitor = &Printer;
    d.visit(5);
}
