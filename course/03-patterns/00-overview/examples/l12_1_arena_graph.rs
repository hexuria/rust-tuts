// Overview lesson 12: Arenas and index-based graphs

use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NodeId(u32);

#[derive(Default)]
struct Graph { names: Vec<&'static str>, adj: Vec<Vec<NodeId>> }

impl Graph {
    fn add(&mut self, name: &'static str) -> NodeId {
        self.names.push(name);
        self.adj.push(Vec::new());
        NodeId(self.names.len() as u32 - 1)
    }
    fn link(&mut self, a: NodeId, b: NodeId) { self.adj[a.0 as usize].push(b); }

    /// Hop distance from `start` to every node, by breadth-first search.
    fn distances(&self, start: NodeId) -> Vec<Option<u32>> {
        let mut dist = vec![None; self.names.len()];
        dist[start.0 as usize] = Some(0);
        let mut queue = VecDeque::from([start]);
        while let Some(n) = queue.pop_front() {
            for &m in &self.adj[n.0 as usize] {
                if dist[m.0 as usize].is_none() {
                    dist[m.0 as usize] = Some(dist[n.0 as usize].unwrap() + 1);
                    queue.push_back(m);
                }
            }
        }
        dist
    }
}

fn main() {
    let mut g = Graph::default();
    let (a, b, c) = (g.add("a"), g.add("b"), g.add("c"));
    g.add("d"); // never linked
    g.link(a, b);
    g.link(b, c);
    g.link(c, a); // a cycle: no Rc, no Weak, no RefCell
    println!("{:?}", g.distances(a)); // [Some(0), Some(1), Some(2), None]
    println!("{:?}", g.adj[c.0 as usize]); // [NodeId(0)]
}

// expect-stdout:
// [Some(0), Some(1), Some(2), None]
// [NodeId(0)]
