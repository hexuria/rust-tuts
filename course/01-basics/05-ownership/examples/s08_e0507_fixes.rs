// Lesson section 8: four ways around E0507 in a method

struct User { name: String, email: Option<String> }

impl User {
    // fn name(&self) -> String { self.name }
    // error[E0507]: cannot move out of `self.name` which is behind a shared reference

    fn name(&self) -> &str { &self.name }                 // 1. return a borrow
    fn name_owned(&self) -> String { self.name.clone() }  // 2. clone
    fn into_name(self) -> String { self.name }            // 3. take self by value
    fn take_name(&mut self) -> String {                  // 4. swap in a default
        std::mem::take(&mut self.name)                   //    leaves ""
    }
    fn take_email(&mut self) -> Option<String> {
        self.email.take()                               //    leaves None
    }
}

fn main() {
    let mut u = User { name: "ana".into(), email: Some("ana@example.com".into()) };
    println!("{} {}", u.name(), u.name_owned());
    println!("{:?} {:?}", u.take_name(), u.take_email());
    println!("{:?} {:?}", u.name, u.email);              // "" None
    let u2 = User { name: "bo".into(), email: None };
    println!("{}", u2.into_name());
}

// expect-stdout:
// ana ana
// "ana" Some("ana@example.com")
// "" None
// bo
