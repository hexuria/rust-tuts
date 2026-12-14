// Lesson section 7: Deleting nodes

struct Graph {
    nodes: Vec<Option<String>>, // None = tombstone
    adj: Vec<Vec<usize>>,
}

impl Graph {
    fn remove(&mut self, id: usize) -> Option<String> {
        let name = self.nodes[id].take()?;
        self.adj[id].clear();
        for list in &mut self.adj {
            list.retain(|&m| m != id); // drop edges into the dead node
        }
        Some(name)
    }

    fn live(&self) -> impl Iterator<Item = (usize, &str)> {
        self.nodes.iter().enumerate().filter_map(|(i, n)| Some((i, n.as_deref()?)))
    }
}

fn main() {
    let mut g = Graph {
        nodes: ["a", "b", "c", "d"].map(|s| Some(s.to_string())).into(),
        adj: vec![vec![1, 2], vec![2], vec![3], vec![]],
    };
    println!("{:?}", g.remove(1));
    println!("{:?}", g.remove(1)); // already gone: no panic, no wrong node
    println!("{:?}", g.live().collect::<Vec<_>>());
    println!("{:?} slots: {}", g.adj, g.nodes.len());
}

// expect-stdout:
// Some("b")
// None
// [(0, "a"), (2, "c"), (3, "d")]
// [[2], [], [3], []] slots: 4
