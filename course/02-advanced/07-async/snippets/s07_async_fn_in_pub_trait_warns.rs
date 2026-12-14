// expect-warning: use of `async fn` in public traits is discouraged as auto trait bounds cannot be specified
// Lesson section 7: Async in traits and closures

pub trait Store {
    async fn get(&self, key: u32) -> Option<String>;
}
