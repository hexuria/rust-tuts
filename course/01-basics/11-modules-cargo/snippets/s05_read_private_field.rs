// Lesson section 5: reading a private field outside the module
// expect-error: E0616

mod users {
    pub struct User {
        pub name: String,
        id: u32,
    }

    impl User {
        pub fn new(name: &str) -> User {
            User { name: name.to_string(), id: 7 }
        }

        pub fn id(&self) -> u32 {
            self.id
        }
    }
}

fn main() {
    let u = users::User::new("ada");
    println!("{} {}", u.name, u.id());
    println!("{}", u.id);
}
