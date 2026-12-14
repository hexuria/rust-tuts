// Lesson section 4: Commands as boxed closures
// Quiz: calling an FnOnce through a shared reference is E0507.
// expect-error: E0507

fn main() {
    let mut log: Vec<String> = Vec::new();
    let jobs: Vec<Box<dyn FnOnce(&mut Vec<String>)>> = vec![
        Box::new(|l| l.push("a".into())),
        Box::new(|l| l.push("b".into())),
    ];
    for job in &jobs {
        job(&mut log);
    }
    println!("{log:?}");
}
