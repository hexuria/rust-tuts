// Lesson section 5: a struct literal outside the module needs every field to be visible
// expect-error: E0451

mod users {
    #[derive(Debug)]
    pub struct User {
        pub name: String,
        id: u32,
    }
}

fn main() {
    let u = users::User { name: "ada".to_string(), id: 1 };
    println!("{u:?}");
}
