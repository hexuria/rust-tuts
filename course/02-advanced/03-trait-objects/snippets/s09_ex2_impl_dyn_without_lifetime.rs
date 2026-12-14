// Lesson section 9: Exercises (exercise 2)
// expect-error: E0597
// Without `+ '_`, `impl dyn Store` means `impl dyn Store + 'static`, so a borrowing store cannot use get_as.

use std::str::FromStr;

trait Store {
    fn raw(&self, key: &str) -> Option<String>;
}

impl dyn Store {
    fn get_as<T: FromStr>(&self, key: &str) -> Option<T> {
        self.raw(key)?.parse().ok()
    }
}

struct Borrowing<'a>(&'a str);
impl Store for Borrowing<'_> {
    fn raw(&self, _key: &str) -> Option<String> { Some(self.0.to_string()) }
}

fn main() {
    let local = String::from("x");
    let b = Borrowing(&local);
    let bd: &dyn Store = &b;
    assert_eq!(bd.get_as::<String>("any"), Some("x".to_string()));
}
