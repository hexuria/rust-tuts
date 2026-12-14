// Lesson section 2: Scoped threads (a wrapper with the same bounds as `Scope::spawn`)

use std::thread::{Scope, ScopedJoinHandle};

fn my_scoped_spawn<'scope, 'env, F, T>(
    s: &'scope Scope<'scope, 'env>,
    f: F,
) -> ScopedJoinHandle<'scope, T>
where
    F: FnOnce() -> T + Send + 'scope,
    T: Send + 'scope,
{
    s.spawn(f)
}

// Added so the example runs: the wrapper can borrow `data` like `Scope::spawn` can.
fn main() {
    let data = [1, 2, 3];
    let sum = std::thread::scope(|s| my_scoped_spawn(s, || data.iter().sum::<i32>()).join().unwrap());
    println!("{sum}");
}

// expect-stdout:
// 6
