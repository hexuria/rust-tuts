// Lesson section 07: Box<dyn Error + Send + Sync> and downcasting
// expect-error: E0277

use std::error::Error;
use std::thread;

fn job() -> Result<u32, Box<dyn Error>> {
    Ok("7".parse::<u32>()?)
}

fn main() {
    let h = thread::spawn(job);
    println!("{:?}", h.join().unwrap().is_ok());
}
