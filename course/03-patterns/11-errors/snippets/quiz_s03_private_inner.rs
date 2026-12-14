// Lesson section 03: Opaque error types (quiz)
// expect-error: E0616

mod config {
    #[derive(Debug)]
    pub struct Error {
        key: String,
    }

    impl Error {
        pub fn key(&self) -> &str {
            &self.key
        }
    }

    pub fn missing(key: &str) -> Error {
        Error { key: key.to_string() }
    }
}

fn main() {
    let e = config::missing("port");
    println!("{}", e.key);
}
