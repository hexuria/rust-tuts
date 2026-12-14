// Lesson section 2: Nodes in a Vec, links as indices

#![allow(dead_code)]
use std::mem::size_of;
use std::num::NonZeroU32;

struct NodeId(u32);
struct NodeIdNz(NonZeroU32);

fn main() {
    println!("{} {}", size_of::<NodeId>(), size_of::<Option<NodeId>>());
    println!("{} {}", size_of::<NodeIdNz>(), size_of::<Option<NodeIdNz>>());
}

// expect-stdout:
// 4 8
// 4 4
