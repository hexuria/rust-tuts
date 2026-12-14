//! Exercises for the "Ownership, properly" lesson.
//!
//! Replace each `todo!()` with your implementation, then run
//! `cargo test -p basics-05-ownership`.

/// Exercise 1 (easy): stop moving.
///
/// The starting code in the lesson,
///
/// ```text
/// fn print_len(s: String) { println!("{} has {} bytes", s, s.len()); }
/// let s = String::from("ferris");
/// print_len(s);
/// print_len(s);   // error[E0382]: use of moved value: `s`
/// ```
///
/// fails because the first call moves `s`. Here `print_len` returns its line
/// instead of printing it: `len_message("ferris")` is `"ferris has 6 bytes"`.
/// It takes `&str`, so it only borrows.
pub fn len_message(s: &str) -> String {
    let _ = s;
    todo!("exercise 1: len_message")
}

/// Exercise 1, continued: build both lines from the same owned `s`, without
/// `clone()`. (Passing `s` by value twice is exactly the E0382 above.)
pub fn both_messages(s: String) -> (String, String) {
    let _ = s;
    todo!("exercise 1: call len_message twice without moving s")
}

/// Exercise 2 (medium): predict the drops.
///
/// Return, line by line, the exact output of this program (with `Noisy` from
/// section 4, whose `drop` prints `drop <name>`). Write your prediction
/// before you run it; the test runs the program and compares.
///
/// ```text
/// fn eat(n: Noisy) { println!("eating {}", n.0); }
///
/// fn main() {
///     let x = Noisy("x");
///     let y = Noisy("y");
///     eat(x);
///     let _z = Noisy("z");
///     let _ = y;
///     println!("end");
/// }
/// ```
pub fn predicted_drop_output() -> Vec<&'static str> {
    todo!("exercise 2: your predicted output lines")
}

/// Exercise 3 (medium): drain an inbox.
pub struct Inbox {
    pub messages: Vec<String>,
}

impl Inbox {
    /// The most recent message (the last one), borrowed.
    pub fn latest(&self) -> Option<&String> {
        todo!("exercise 3: latest")
    }

    /// Hand back every message, in order, without cloning, and leave the inbox
    /// empty but usable.
    pub fn drain_all(&mut self) -> Vec<String> {
        todo!("exercise 3: drain_all")
    }
}

/// Exercise 4 (hard): a user with a name.
pub struct User {
    pub name: String,
}

/// Exercise 4: install `new_name` and return the old name, with no clone and
/// no `Default` requirement on the field type.
pub fn rename(u: &mut User, new_name: String) -> String {
    let _ = (u, new_name);
    todo!("exercise 4: rename")
}
