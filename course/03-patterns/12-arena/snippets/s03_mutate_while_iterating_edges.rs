// Lesson section 3: Borrowing two nodes at once
// expect-error: E0502

struct Node {
    score: u32,
    edges: Vec<usize>,
}

fn main() {
    let mut nodes = vec![
        Node { score: 0, edges: vec![1, 2] },
        Node { score: 0, edges: vec![] },
        Node { score: 0, edges: vec![] },
    ];
    for &t in &nodes[0].edges {
        nodes[t].score += 1;
    }
}
