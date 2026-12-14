// Overview lesson 7: Command and undo (quiz)
// expect-error: E0499

fn main() {
    let mut count = 0;
    let mut queue: Vec<Box<dyn FnMut() + '_>> = Vec::new();
    queue.push(Box::new(|| count += 1));
    queue.push(Box::new(|| count += 10));
    for c in queue.iter_mut() {
        c();
    }
}
