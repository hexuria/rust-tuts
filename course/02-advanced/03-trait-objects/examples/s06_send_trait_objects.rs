// Lesson section 6: Object lifetimes and auto traits
// expect-stdout:
// ok

use std::thread;

trait Task {
    fn run(&self) -> u32;
}
struct Add(u32, u32);
impl Task for Add { fn run(&self) -> u32 { self.0 + self.1 } }

fn main() {
    let tasks: Vec<Box<dyn Task + Send>> = vec![Box::new(Add(1, 2)), Box::new(Add(3, 4))];
    let handle = thread::spawn(move || tasks.iter().map(|t| t.run()).sum::<u32>());
    assert_eq!(handle.join().unwrap(), 10);
    println!("ok");
}
