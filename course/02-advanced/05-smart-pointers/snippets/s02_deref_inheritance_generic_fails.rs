// Lesson section 2: Deref and DerefMut: what makes a pointer feel like a pointer
// expect-error: E0277

use std::fmt::Display;
use std::ops::Deref;

struct Person { name: String }
impl Display for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

// Anti-pattern: Deref used as "inheritance"
struct Employee { person: Person, salary: u32 }
impl Deref for Employee {
    type Target = Person;
    fn deref(&self) -> &Person { &self.person }
}

fn show(x: &impl Display) {
    println!("{x}");
}

fn main() {
    let e = Employee { person: Person { name: "Ana".into() }, salary: 1 };
    println!("{} {}", e.name, e.salary); // field access auto-derefs
    show(&e);
}
