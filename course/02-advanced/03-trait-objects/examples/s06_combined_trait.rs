// Lesson section 6: Object lifetimes and auto traits

use std::fmt::{Debug, Display};

// Workaround: a new trait with both as supertraits, plus a blanket impl
trait Both: Display + Debug {}
impl<T: Display + Debug + ?Sized> Both for T {}

fn show(x: &dyn Both) -> String { format!("{x} {x:?}") }

fn main() {
    assert_eq!(show(&"hi"), "hi \"hi\"");
    let boxed: Box<dyn Both + Send + Sync> = Box::new(7);
    assert_eq!(show(&*boxed), "7 7");
    println!("ok");
}

// expect-stdout:
// ok
