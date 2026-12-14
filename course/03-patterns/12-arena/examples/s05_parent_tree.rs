// Lesson section 5: A doubly linked list and a tree, by index

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NodeId(u32);

struct TreeNode {
    name: String,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
}

struct Tree {
    nodes: Vec<TreeNode>,
}

impl Tree {
    fn new(root: &str) -> Self {
        Tree { nodes: vec![TreeNode { name: root.to_string(), parent: None, children: Vec::new() }] }
    }

    fn root(&self) -> NodeId {
        NodeId(0)
    }

    fn node(&self, id: NodeId) -> &TreeNode {
        &self.nodes[id.0 as usize]
    }

    fn add_child(&mut self, parent: NodeId, name: &str) -> NodeId {
        let id = NodeId(self.nodes.len() as u32);
        self.nodes.push(TreeNode { name: name.to_string(), parent: Some(parent), children: Vec::new() });
        self.nodes[parent.0 as usize].children.push(id);
        id
    }

    /// Names from `id` up to the root. No borrow guards, no upgrade().
    fn path_to_root(&self, mut id: NodeId) -> Vec<&str> {
        let mut path = vec![self.node(id).name.as_str()];
        while let Some(p) = self.node(id).parent {
            path.push(&self.node(p).name);
            id = p;
        }
        path
    }

    /// Depth-first outline with an explicit stack: no recursion limit.
    fn outline(&self) -> String {
        let mut out = String::new();
        let mut stack = vec![(self.root(), 0)];
        while let Some((id, depth)) = stack.pop() {
            out += &format!("{}{}\n", "  ".repeat(depth), self.node(id).name);
            for &c in self.node(id).children.iter().rev() {
                stack.push((c, depth + 1));
            }
        }
        out
    }
}

fn main() {
    let mut t = Tree::new("src");
    let bin = t.add_child(t.root(), "bin");
    t.add_child(bin, "main.rs");
    let net = t.add_child(t.root(), "net");
    let tcp = t.add_child(net, "tcp.rs");
    t.add_child(net, "udp.rs");

    println!("{:?}", t.path_to_root(tcp));
    print!("{}", t.outline());
}

// expect-stdout:
// ["tcp.rs", "net", "src"]
// src
//   bin
//     main.rs
//   net
//     tcp.rs
//     udp.rs
