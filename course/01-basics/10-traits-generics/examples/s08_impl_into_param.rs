// Lesson section 8: taking `impl Into<T>` makes an API pleasant to call

struct User {
    name: String,
}

impl User {
    fn new(name: impl Into<String>) -> User {
        User { name: name.into() }
    }
}

fn main() {
    let a = User::new("ada");                  // &str
    let b = User::new(String::from("grace"));  // String, moved in without a copy
    println!("{} {}", a.name, b.name);         // ada grace
}

// expect-stdout:
// ada grace
