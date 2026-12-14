// Lesson section 5: Structs, enums and privacy

mod users {
    #[derive(Debug)]
    pub struct User {
        pub name: String,
        id: u32, // private
    }

    impl User {
        pub fn new(name: &str) -> User {
            User { name: name.to_string(), id: next_id() } // fine inside `users`
        }

        pub fn id(&self) -> u32 { // a read-only accessor
            self.id
        }
    }

    fn next_id() -> u32 {
        7
    }
}

fn main() {
    let mut u = users::User::new("ada");
    u.name.push_str(" lovelace");        // pub field: read and write
    println!("{} #{}", u.name, u.id());  // ada lovelace #7
    println!("{u:?}");                   // Debug still shows every field
}

// expect-stdout:
// ada lovelace #7
// User { name: "ada lovelace", id: 7 }
