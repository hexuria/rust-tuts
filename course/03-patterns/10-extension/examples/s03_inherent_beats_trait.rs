// Lesson section 03: Method resolution and name conflicts

struct Meters(f64);

impl Meters {
    fn describe(&self) -> String {
        format!("inherent {}", self.0)
    }
}

trait Describe {
    fn describe(&self) -> String;
}

impl Describe for Meters {
    fn describe(&self) -> String {
        format!("trait {}", self.0)
    }
}

fn main() {
    let m = Meters(1.5);
    println!("{}", m.describe()); // inherent 1.5
    println!("{}", Describe::describe(&m)); // trait 1.5
    println!("{}", <Meters as Describe>::describe(&m)); // trait 1.5
}

// expect-stdout:
// inherent 1.5
// trait 1.5
// trait 1.5
