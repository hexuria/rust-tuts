// Overview section 3: Trait objects and dispatch (quiz)
// expect-error: E0038
// A generic method makes the trait not dyn compatible.

trait Store {
    fn put<T: ToString>(&mut self, value: T);
}

fn use_it(_s: &dyn Store) {}

fn main() {}
