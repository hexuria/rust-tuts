// Lesson section 4: move closures
// expect-error: E0373

use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let h = thread::spawn(|| println!("{v:?}"));
    // error[E0373]: closure may outlive the current function, but it borrows `v`, which is owned by the current function
    h.join().unwrap();
}
