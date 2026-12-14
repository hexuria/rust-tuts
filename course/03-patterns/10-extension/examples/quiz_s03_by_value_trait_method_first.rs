// Lesson section 03: Method resolution and name conflicts (quiz)

#[derive(Clone, Copy)]
struct Meters(f64);

impl Meters {
    fn label(&self) -> String {
        format!("inherent {}", self.0)
    }
}

trait Label {
    fn label(self) -> String;
}

impl Label for Meters {
    fn label(self) -> String {
        format!("trait {}", self.0)
    }
}

fn main() {
    let m = Meters(2.5);
    println!("{}", m.label());
    println!("{}", (&m).label());
}

// expect-stdout:
// trait 2.5
// inherent 2.5
