// Overview section 11 quiz: a struct literal outside the module needs every field to be visible
// expect-error: E0451

mod library {
    pub struct Book {
        pub title: String,
        isbn: u64,
    }

    impl Book {
        pub fn isbn(&self) -> u64 {
            self.isbn
        }
    }
}

fn main() {
    let b = library::Book { title: "Dune".to_string(), isbn: 1 };
    println!("{} {}", b.title, b.isbn());
}
