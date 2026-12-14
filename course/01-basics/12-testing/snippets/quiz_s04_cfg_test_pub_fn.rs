// Lesson section 4 quiz: integration tests link the library built without cfg(test)
// expect-error: E0425

mod mylib {
    #[cfg(test)]
    pub fn sample_prices() -> Vec<&'static str> {
        vec!["12.50", "3"]
    }
}

// Stands in for tests/prices.rs, which sees the library as a normal (non-test) build.
fn main() {
    for p in mylib::sample_prices() {
        println!("{p}");
    }
}
