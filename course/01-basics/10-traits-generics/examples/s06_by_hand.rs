// Lesson section 6: implementing PartialEq, Eq, Hash, PartialOrd and Ord by hand

use std::cmp::Ordering;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

// Two books are the same book when the ISBN matches, whatever the title says.
#[derive(Debug, Clone)]
struct Book {
    isbn: u64,
    title: String,
}

impl PartialEq for Book {
    fn eq(&self, other: &Self) -> bool {
        self.isbn == other.isbn
    }
}

impl Eq for Book {}                      // no methods: a promise that eq is a full equivalence

impl Hash for Book {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.isbn.hash(state);           // hash exactly the fields that eq compares
    }
}

// Tasks sort by priority, highest first.
#[derive(Debug, PartialEq, Eq)]
struct Task {
    priority: u8,
    name: String,
}

impl Ord for Task {
    fn cmp(&self, other: &Self) -> Ordering {
        other.priority.cmp(&self.priority)      // reversed: high first
            .then(self.name.cmp(&other.name))   // tie-break by name
    }
}

impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))                        // always agree with Ord
    }
}

fn main() {
    let a = Book { isbn: 42, title: String::from("Rust") };
    let b = Book { isbn: 42, title: String::from("The Rust Book") };
    println!("{}", a == b);                         // true
    let shelf: HashSet<Book> = [a, b].into_iter().collect();
    println!("{}", shelf.len());                    // 1
    for book in &shelf {
        println!("kept: {}", book.title);           // kept: Rust (the first one inserted stays)
    }

    let mut tasks = vec![
        Task { priority: 1, name: String::from("lunch") },
        Task { priority: 9, name: String::from("deploy") },
        Task { priority: 9, name: String::from("backup") },
    ];
    tasks.sort();
    for t in &tasks {
        println!("{} {}", t.priority, t.name);
    }
    // 9 backup
    // 9 deploy
    // 1 lunch
}

// expect-stdout:
// true
// 1
// kept: Rust
// 9 backup
// 9 deploy
// 1 lunch
