// Lesson section 6: Disambiguation and method resolution
// expect-error: E0034
// Two trait methods named `fly` and no inherent one: `h.fly()` is ambiguous.

trait Pilot {
    fn fly(&self) -> &'static str;
}

trait Wizard {
    fn fly(&self) -> &'static str;
}

struct Human;

impl Pilot for Human {
    fn fly(&self) -> &'static str {
        "captain speaking"
    }
}

impl Wizard for Human {
    fn fly(&self) -> &'static str {
        "up!"
    }
}

fn main() {
    let h = Human;
    println!("{}", h.fly());
}
