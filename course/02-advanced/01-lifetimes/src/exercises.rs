//! Exercises for "Lifetimes in depth" (section 9 of `README.md`).
//!
//! Replace every `todo!()` and run `cargo test -p advanced-01-lifetimes`.
//! The signatures are already the fixed ones, because the tests have to compile
//! against them. The broken starting points from the README are in
//! `snippets/s09*.rs`: fix those first, then implement the functions here.

/// Exercise 1: one lifetime or two?
///
/// The README version, `struct Pair<'a> { key: &'a str, value: &'a str }` with
/// `fn key(&self) -> &'a str`, ties the key to the shorter of the two borrows
/// (`snippets/s09a_ex1_one_lifetime_start.rs` fails with E0597).
/// Here each field has its own lifetime. Implement the methods so that each
/// result borrows only from its own source.
pub struct Pair<'k, 'v> {
    pub key: &'k str,
    pub value: &'v str,
}

impl<'k, 'v> Pair<'k, 'v> {
    /// Builds a pair from two independent sources.
    pub fn new(key: &'k str, value: &'v str) -> Self {
        let _ = (key, value);
        todo!()
    }

    /// The key, borrowed from the key's source only.
    pub fn key(&self) -> &'k str {
        todo!()
    }

    /// The value, borrowed from the value's source only.
    pub fn value(&self) -> &'v str {
        todo!()
    }
}

/// Exercise 1, continued: split `line` at the first `=`, normalise the value
/// into a local `String` (trimmed and lowercased), build a [`Pair`] from the
/// trimmed key slice and that local value, and return the pair's key.
///
/// The local `String` dies at the end of the function, so this only compiles
/// because `Pair::key` returns `&'k str`. A line without `=` is all key.
pub fn key_of(line: &str) -> &str {
    let _ = line;
    todo!()
}

/// Exercise 2: a tokenizer whose tokens outlive it.
///
/// Iterates over the whitespace-separated tokens of the input. Tokens must stay
/// usable after the iterator is dropped and while you keep calling `next`.
/// Do not use `split_whitespace`.
pub struct Tokens<'a> {
    /// The input that has not been consumed yet.
    pub rest: &'a str,
}

/// Exercise 2: starts a [`Tokens`] iterator over `input`.
pub fn tokens(input: &str) -> Tokens<'_> {
    let _ = input;
    todo!()
}

impl<'a> Iterator for Tokens<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        todo!()
    }
}

/// Exercise 3: fix the invariance trap.
///
/// The README version is `fn add<'a>(names: &'a mut Vec<&'a str>, name: &'a str)`:
/// called twice it fails with E0499 (`snippets/s09c_ex3_invariance_trap_start.rs`).
/// The signature below is the fixed one. Push `name` onto `names`.
pub fn add<'a>(names: &mut Vec<&'a str>, name: &'a str) {
    let _ = (names, name);
    todo!()
}

/// Exercise 3, continued: push every name of `new` by calling [`add`] in a loop.
/// With the README's broken signature, the loop itself fails with E0499.
pub fn add_all<'a>(names: &mut Vec<&'a str>, new: &[&'a str]) {
    let _ = (names, new);
    todo!()
}

/// Exercise 4: iterate a generic collection by reference.
///
/// The README version puts `'a` on the function (`fn count_and_len<'a, C: 'a>`),
/// which fails with E0597 (`snippets/s09d_ex4_lifetime_param_start.rs`). The
/// higher-ranked bound below is the fix. Return the number of strings and the
/// sum of their lengths in bytes. Iterate `&c` twice (once to count, once to
/// sum the lengths), without cloning.
pub fn count_and_len<C>(c: C) -> (usize, usize)
where
    for<'a> &'a C: IntoIterator<Item = &'a String>,
{
    let _ = c;
    todo!()
}
