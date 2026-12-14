// Lesson section 1: Why graphs fight single ownership
// expect-error: E0382

struct Node {
    value: i32,
    next: Option<Box<Node>>,
    prev: Option<Box<Node>>,
}

fn main() {
    let mut a = Box::new(Node { value: 1, next: None, prev: None });
    let mut b = Box::new(Node { value: 2, next: None, prev: None });
    a.next = Some(b); // a owns b
    b.prev = Some(a); // b owns a?
}
