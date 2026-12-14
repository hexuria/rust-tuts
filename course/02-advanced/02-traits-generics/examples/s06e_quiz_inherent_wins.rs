// Lesson section 6: Disambiguation and method resolution (quiz)
// The quiz lines with the three `fly` methods from the section.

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

impl Human {
    fn fly(&self) -> &'static str {
        "waving arms"
    }
}

fn main() {
    let h = Human;
    println!("{}", h.fly());
}

// expect-stdout:
// waving arms
