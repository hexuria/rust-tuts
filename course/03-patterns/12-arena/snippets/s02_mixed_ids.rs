// Lesson section 2: Nodes in a Vec, links as indices
// expect-error: E0308

#[derive(Clone, Copy)]
struct NodeId(u32);
#[derive(Clone, Copy)]
struct EdgeId(u32);

struct Graph {
    names: Vec<&'static str>,
    edges: Vec<(NodeId, NodeId)>,
}

impl Graph {
    fn name(&self, id: NodeId) -> &str {
        self.names[id.0 as usize]
    }
    fn edge(&self, id: EdgeId) -> (NodeId, NodeId) {
        self.edges[id.0 as usize]
    }
}

fn main() {
    let g = Graph { names: vec!["a", "b"], edges: vec![(NodeId(0), NodeId(1))] };
    let e = EdgeId(0);
    let (from, _to) = g.edge(e);
    println!("{}", g.name(from));
    println!("{}", g.name(e)); // an edge id where a node id belongs
}
