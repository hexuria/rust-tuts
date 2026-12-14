// Lesson section 9: Exercises
// expect-error: E0038

use std::str::FromStr;

trait Store {
    fn raw(&self, key: &str) -> Option<String>;
    fn empty() -> Self;
    fn get<T: FromStr>(&self, key: &str) -> Option<T> {
        self.raw(key)?.parse().ok()
    }
}

fn _use(_s: &dyn Store) {}
