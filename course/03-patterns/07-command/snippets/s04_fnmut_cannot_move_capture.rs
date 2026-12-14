// Lesson section 4: Commands as boxed closures
// An FnMut closure cannot move a captured String out: E0507.
// expect-error: E0507

fn main() {
    let msg = String::from("saved");
    let mut ops: Vec<Box<dyn FnMut(&mut Vec<String>)>> = Vec::new();
    ops.push(Box::new(move |log| log.push(msg)));
    let mut log = Vec::new();
    for op in ops.iter_mut() {
        op(&mut log);
    }
    println!("{log:?}");
}
