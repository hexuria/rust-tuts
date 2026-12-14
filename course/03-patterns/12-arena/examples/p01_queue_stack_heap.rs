// Primer: Before the exercises
// expect-stdout:
// Some(NodeId(1))
// Some(NodeId(3))
// Some(NodeId(5))
// [1, 4, 5]
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct NodeId(u32);

fn main() {
    // VecDeque as a FIFO queue: push at the back, pop at the front (BFS).
    let mut queue = VecDeque::from([NodeId(1), NodeId(2)]);
    queue.push_back(NodeId(3));
    println!("{:?}", queue.pop_front()); // Some(NodeId(1))

    // Vec as a LIFO stack: push and pop at the same end (DFS).
    let mut stack = vec![NodeId(1), NodeId(2)];
    stack.push(NodeId(3));
    println!("{:?}", stack.pop()); // Some(NodeId(3))

    // BinaryHeap pops the largest item first; the derived Ord compares the u32.
    let mut max: BinaryHeap<NodeId> = [5, 1, 4].map(NodeId).into_iter().collect();
    println!("{:?}", max.pop()); // Some(NodeId(5))

    // Reverse flips the order, so the heap pops the smallest first.
    // `Reverse` and `NodeId` are functions too, so `.map(Reverse)` works.
    let mut min: BinaryHeap<Reverse<NodeId>> = [5, 1, 4].map(NodeId).into_iter().map(Reverse).collect();
    let mut order = Vec::new();
    while let Some(Reverse(n)) = min.pop() {
        order.push(n.0);
    }
    println!("{order:?}"); // [1, 4, 5]
}
