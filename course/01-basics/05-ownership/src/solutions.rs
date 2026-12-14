//! Reference solutions for the "Ownership, properly" lesson.

/// Exercise 1: borrowing (`&str`) instead of taking ownership.
pub fn len_message(s: &str) -> String {
    format!("{} has {} bytes", s, s.len())
}

/// Exercise 1: `&s` (a `&String`) coerces to `&str`, and `s` is never moved.
pub fn both_messages(s: String) -> (String, String) {
    (len_message(&s), len_message(&s))
}

/// Exercise 2: `x` moves into `eat` and is dropped when `eat` returns.
/// `let _ = y;` binds nothing and, since `y` is a place, moves nothing.
/// At the end of `main`, locals drop in reverse order: `_z`, then `y`.
pub fn predicted_drop_output() -> Vec<&'static str> {
    vec!["eating x", "drop x", "end", "drop z", "drop y"]
}

/// Exercise 3: an inbox of messages.
pub struct Inbox {
    pub messages: Vec<String>,
}

impl Inbox {
    pub fn latest(&self) -> Option<&String> {
        self.messages.last()
    }

    /// `mem::take` swaps in `Vec::new()` (which does not allocate) and returns
    /// the old vector.
    pub fn drain_all(&mut self) -> Vec<String> {
        std::mem::take(&mut self.messages)
    }
}

/// Exercise 4: a user with a name.
pub struct User {
    pub name: String,
}

/// Exercise 4: `mem::replace` writes the new value and returns the old one, so
/// the field is never left uninitialised.
pub fn rename(u: &mut User, new_name: String) -> String {
    std::mem::replace(&mut u.name, new_name)
}
