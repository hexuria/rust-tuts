// Lesson section 9: Typed arenas that hand out references
// expect-error: E0597

use std::cell::RefCell;

struct Node<'a> {
    name: &'static str,
    edges: RefCell<Vec<&'a Node<'a>>>,
}

impl Drop for Node<'_> {
    fn drop(&mut self) {
        // Could follow self.edges to a node that is already dropped.
        println!("drop {}", self.name);
    }
}

fn main() {
    // Any owner works for the demonstration; here two nodes in an array.
    let nodes = [
        Node { name: "a", edges: RefCell::new(Vec::new()) },
        Node { name: "b", edges: RefCell::new(Vec::new()) },
    ];
    nodes[0].edges.borrow_mut().push(&nodes[1]);
    nodes[1].edges.borrow_mut().push(&nodes[0]);
}
