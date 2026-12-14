// Overview section 11: Modules, crates and Cargo

mod library {
    pub struct Book {
        pub title: String,
        isbn: u64, // private: set once, read through a method
    }

    impl Book {
        pub fn new(title: &str, isbn: u64) -> Book {
            Book { title: title.to_string(), isbn }
        }

        pub fn isbn(&self) -> u64 {
            self.isbn
        }
    }

    pub mod catalog {
        use super::Book; // a child sees its parent's items through super

        pub fn find(title: &str) -> Option<Book> {
            (title == "Dune").then(|| Book::new(title, 9780441013593))
        }
    }
}

use library::catalog; // functions: import the module, call catalog::find

fn main() {
    if let Some(book) = catalog::find("Dune") {
        println!("{} has ISBN {}", book.title, book.isbn()); // Dune has ISBN 9780441013593
    }
}

// expect-stdout:
// Dune has ISBN 9780441013593
