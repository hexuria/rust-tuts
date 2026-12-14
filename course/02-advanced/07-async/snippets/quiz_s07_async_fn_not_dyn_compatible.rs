// expect-error: E0038
// Lesson section 7: Async in traits and closures

trait Store {
    async fn get(&self, key: u32) -> Option<String>;
}

fn use_it(_s: &dyn Store) {}
