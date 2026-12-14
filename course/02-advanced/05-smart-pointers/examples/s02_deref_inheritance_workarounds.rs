// Lesson section 2: Deref and DerefMut: what makes a pointer feel like a pointer
// The definitions are the ones from the failing block above, plus `show_person`.

use std::fmt::Display;
use std::ops::Deref;

struct Person { name: String }
impl Display for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

struct Employee { person: Person, salary: u32 }
impl Deref for Employee {
    type Target = Person;
    fn deref(&self) -> &Person { &self.person }
}

fn show(x: &impl Display) {
    println!("{x}");
}

// A function that takes the concrete target type.
fn show_person(p: &Person) {
    println!("person {}", p.name);
}

fn main() {
    let e = Employee { person: Person { name: "Ana".into() }, salary: 1 };
    println!("{} {}", e.name, e.salary);
    show(&*e);        // explicit deref: works
    show_person(&e);  // concrete target type: coercion applies
}

// expect-stdout:
// Ana 1
// Ana
// person Ana
