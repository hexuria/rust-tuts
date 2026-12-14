// Lesson section 4: Commands as boxed closures
// Quiz: calling a Box<dyn FnOnce> twice is E0382.
// expect-error: E0382

fn main() {
    let job: Box<dyn FnOnce() -> String> = Box::new(|| String::from("done"));
    let a = job();
    let b = job();
    println!("{a} {b}");
}
