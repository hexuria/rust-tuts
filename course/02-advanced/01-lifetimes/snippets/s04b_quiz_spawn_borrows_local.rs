// Lesson section 4: 'static: the bound versus the reference (quiz)
// expect-error: E0373

use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let h = thread::spawn(|| {
        println!("{v:?}");
    });
    h.join().unwrap();
}
