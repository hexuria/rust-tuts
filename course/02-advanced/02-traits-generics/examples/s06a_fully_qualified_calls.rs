// Lesson section 6: Disambiguation and method resolution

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
    println!("{}", Pilot::fly(&h)); // captain speaking
    println!("{}", <Human as Wizard>::fly(&h)); // up!
    println!("{}", Human::fly(&h)); // waving arms
}

// expect-stdout:
// captain speaking
// up!
// waving arms
