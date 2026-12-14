//! Reference solutions for the exercises of "Lifetimes in depth".
//! Same public API as `exercises.rs`.

/// Exercise 1: each field has its own lifetime, so `key()` promises only a
/// borrow of the key's source.
pub struct Pair<'k, 'v> {
    pub key: &'k str,
    pub value: &'v str,
}

impl<'k, 'v> Pair<'k, 'v> {
    /// Builds a pair from two independent sources.
    pub fn new(key: &'k str, value: &'v str) -> Self {
        Pair { key, value }
    }

    /// The key, borrowed from the key's source only.
    pub fn key(&self) -> &'k str {
        self.key
    }

    /// The value, borrowed from the value's source only.
    pub fn value(&self) -> &'v str {
        self.value
    }
}

/// Exercise 1, continued: the value lives in a local `String`, the key is
/// returned after the pair and the local are gone.
pub fn key_of(line: &str) -> &str {
    let (key, value) = line.split_once('=').unwrap_or((line, ""));
    let normalised = value.trim().to_lowercase();
    let pair = Pair::new(key.trim(), &normalised);
    debug_assert_eq!(pair.value(), normalised);
    pair.key()
}

/// Exercise 2: the remainder has the input's lifetime, and so do the items.
pub struct Tokens<'a> {
    /// The input that has not been consumed yet.
    pub rest: &'a str,
}

/// Exercise 2: starts a [`Tokens`] iterator over `input`.
pub fn tokens(input: &str) -> Tokens<'_> {
    Tokens { rest: input }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            self.rest = trimmed;
            return None;
        }
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (tok, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(tok)
    }
}

/// Exercise 3: the outer `&mut` keeps its own (elided) lifetime, so each call
/// borrows the vector only for the call.
pub fn add<'a>(names: &mut Vec<&'a str>, name: &'a str) {
    names.push(name);
}

/// Exercise 3, continued.
pub fn add_all<'a>(names: &mut Vec<&'a str>, new: &[&'a str]) {
    for name in new {
        add(names, name);
    }
}

/// Exercise 4: the callee creates the borrows of `c`, so the lifetime belongs
/// in a `for<'a>` binder.
pub fn count_and_len<C>(c: C) -> (usize, usize)
where
    for<'a> &'a C: IntoIterator<Item = &'a String>,
{
    let count = (&c).into_iter().count();
    let mut len = 0;
    for s in &c {
        len += s.len();
    }
    (count, len)
}
