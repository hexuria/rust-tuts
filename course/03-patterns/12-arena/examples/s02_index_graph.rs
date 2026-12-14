// Lesson section 2: Nodes in a Vec, links as indices

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct NodeId(u32);

impl NodeId {
    fn index(self) -> usize {
        self.0 as usize
    }
}

struct Node {
    name: String,
    edges: Vec<NodeId>,
}

#[derive(Default)]
struct Graph {
    nodes: Vec<Node>,
}

impl Graph {
    fn add_node(&mut self, name: &str) -> NodeId {
        let id = NodeId(u32::try_from(self.nodes.len()).expect("more than u32::MAX nodes"));
        self.nodes.push(Node { name: name.to_string(), edges: Vec::new() });
        id
    }

    fn add_edge(&mut self, from: NodeId, to: NodeId) {
        self.nodes[from.index()].edges.push(to);
    }

    fn name(&self, id: NodeId) -> &str {
        &self.nodes[id.index()].name
    }
}

fn main() {
    let mut g = Graph::default();
    let a = g.add_node("a");
    let b = g.add_node("b");
    let c = g.add_node("c");
    g.add_edge(a, b);
    g.add_edge(b, c);
    g.add_edge(c, a); // a cycle: no Rc, no Weak, no RefCell

    let mut cur = a;
    for _ in 0..4 {
        print!("{} -> ", g.name(cur));
        cur = g.nodes[cur.index()].edges[0];
    }
    println!("...");
    println!("{:?}", g.nodes[b.index()].edges);
}

// expect-stdout:
// a -> b -> c -> a -> ...
// [NodeId(2)]
