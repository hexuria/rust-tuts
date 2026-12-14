// Lesson section 2: Nodes in a Vec, links as indices

#![allow(dead_code)]
use std::cell::RefCell;
use std::mem::size_of;
use std::rc::{Rc, Weak};

struct RcNode {
    value: i32,
    next: Option<Rc<RefCell<RcNode>>>,
    prev: Option<Weak<RefCell<RcNode>>>,
}

struct IndexNode {
    value: i32,
    next: Option<u32>,
    prev: Option<u32>,
}

fn main() {
    // Rc allocates a block holding two counts (strong, weak) and the value.
    println!("Rc node, per allocation: {} bytes", 2 * size_of::<usize>() + size_of::<RefCell<RcNode>>());
    println!("index node, in the Vec:  {} bytes", size_of::<IndexNode>());
}

// expect-stdout:
// Rc node, per allocation: 48 bytes
// index node, in the Vec:  20 bytes
