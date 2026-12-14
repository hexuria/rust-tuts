// Lesson section 6: Disambiguation and method resolution

trait Describe {
    fn describe(&self) -> String;
}

struct Thing;

impl Describe for Thing {
    fn describe(&self) -> String {
        "Thing".into()
    }
}

impl Describe for &Thing {
    fn describe(&self) -> String {
        "&Thing".into()
    }
}

fn main() {
    let t = Thing;
    let r = &t;
    println!("{}", t.describe()); // Thing
    println!("{}", r.describe()); // Thing
    println!("{}", (&r).describe()); // &Thing
}

// expect-stdout:
// Thing
// Thing
// &Thing
