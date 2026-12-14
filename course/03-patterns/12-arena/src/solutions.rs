//! Reference solutions for the arena exercises (lesson section 11).
//!
//! `cargo test -p patterns-12-arena --features solutions` runs the tests against this file.

/// A small index graph shared by exercises 1 and 2. It is complete in the stub
/// file too: the exercises are the functions that use it.
pub mod graph {
    /// A node of one `Graph`: an index into its node list.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
    pub struct NodeId(pub u32);

    impl NodeId {
        pub fn index(self) -> usize {
            self.0 as usize
        }
    }

    /// A directed graph stored as adjacency lists.
    #[derive(Debug, Clone, Default)]
    pub struct Graph {
        adj: Vec<Vec<NodeId>>,
    }

    impl Graph {
        pub fn new() -> Self {
            Self::default()
        }

        /// A graph with `n` nodes, `NodeId(0)` to `NodeId(n - 1)`, and the given edges.
        pub fn with_edges(n: u32, edges: &[(u32, u32)]) -> Self {
            let mut g = Graph::new();
            for _ in 0..n {
                g.add_node();
            }
            for &(a, b) in edges {
                g.add_edge(NodeId(a), NodeId(b));
            }
            g
        }

        pub fn add_node(&mut self) -> NodeId {
            let id = NodeId(u32::try_from(self.adj.len()).expect("too many nodes"));
            self.adj.push(Vec::new());
            id
        }

        /// Adds the directed edge `from -> to`. Neighbours keep insertion order.
        pub fn add_edge(&mut self, from: NodeId, to: NodeId) {
            assert!(to.index() < self.adj.len(), "unknown node {to:?}");
            self.adj[from.index()].push(to);
        }

        pub fn neighbors(&self, n: NodeId) -> &[NodeId] {
            &self.adj[n.index()]
        }

        pub fn len(&self) -> usize {
            self.adj.len()
        }

        pub fn is_empty(&self) -> bool {
            self.adj.is_empty()
        }

        /// Every node id, in order.
        pub fn nodes(&self) -> impl Iterator<Item = NodeId> {
            (0..self.adj.len() as u32).map(NodeId)
        }
    }
}

/// Exercise 1: shortest path by breadth-first search.
pub mod path {
    use super::graph::{Graph, NodeId};
    use std::collections::VecDeque;

    /// The shortest path from `from` to `to` (fewest edges), both ends included,
    /// or `None` if `to` is unreachable. `shortest_path(g, a, a)` is `Some(vec![a])`.
    /// When several shortest paths exist, return the one BFS finds first when it
    /// explores neighbours in insertion order.
    pub fn shortest_path(g: &Graph, from: NodeId, to: NodeId) -> Option<Vec<NodeId>> {
        let mut prev: Vec<Option<NodeId>> = vec![None; g.len()];
        let mut seen = vec![false; g.len()];
        let mut queue = VecDeque::from([from]);
        seen[from.index()] = true;
        while let Some(n) = queue.pop_front() {
            if n == to {
                let mut path = vec![to];
                let mut cur = to;
                while let Some(p) = prev[cur.index()] {
                    path.push(p);
                    cur = p;
                }
                path.reverse();
                return Some(path);
            }
            for &m in g.neighbors(n) {
                if !seen[m.index()] {
                    seen[m.index()] = true;
                    prev[m.index()] = Some(n);
                    queue.push_back(m);
                }
            }
        }
        None
    }
}

/// Exercise 2: topological sort (Kahn's algorithm) with cycle detection.
pub mod topo {
    use super::graph::{Graph, NodeId};
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;

    /// Returned when the graph has a cycle.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Cycle {
        /// Every node that could not be ordered (on a cycle or downstream of one),
        /// in ascending order.
        pub stuck: Vec<NodeId>,
    }

    /// An order in which every edge `a -> b` has `a` before `b`. Among the nodes
    /// that are ready at any moment, the smallest id goes first, so the result is
    /// unique. Returns `Err(Cycle)` if no such order exists.
    pub fn topo_sort(g: &Graph) -> Result<Vec<NodeId>, Cycle> {
        let mut in_degree = vec![0usize; g.len()];
        for n in g.nodes() {
            for &m in g.neighbors(n) {
                in_degree[m.index()] += 1;
            }
        }
        let mut ready: BinaryHeap<Reverse<NodeId>> = g
            .nodes()
            .filter(|n| in_degree[n.index()] == 0)
            .map(Reverse)
            .collect();
        let mut order = Vec::with_capacity(g.len());
        while let Some(Reverse(n)) = ready.pop() {
            order.push(n);
            for &m in g.neighbors(n) {
                in_degree[m.index()] -= 1;
                if in_degree[m.index()] == 0 {
                    ready.push(Reverse(m));
                }
            }
        }
        if order.len() == g.len() {
            Ok(order)
        } else {
            let stuck = g.nodes().filter(|n| in_degree[n.index()] > 0).collect();
            Err(Cycle { stuck })
        }
    }
}

/// The tree for exercise 3, complete in the stub file too.
pub mod tree {
    /// A node of one `Tree`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct NodeId(pub u32);

    /// A rooted tree stored as parent links. The root is `NodeId(0)`.
    #[derive(Debug, Clone)]
    pub struct Tree {
        parent: Vec<Option<NodeId>>,
    }

    impl Default for Tree {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Tree {
        /// A tree with only the root.
        pub fn new() -> Self {
            Tree { parent: vec![None] }
        }

        pub fn root(&self) -> NodeId {
            NodeId(0)
        }

        pub fn add_child(&mut self, parent: NodeId) -> NodeId {
            assert!((parent.0 as usize) < self.parent.len(), "unknown node");
            self.parent.push(Some(parent));
            NodeId(self.parent.len() as u32 - 1)
        }

        pub fn parent(&self, n: NodeId) -> Option<NodeId> {
            self.parent[n.0 as usize]
        }
    }
}

/// Exercise 3: depth and lowest common ancestor in a tree with parent links.
pub mod lca {
    use super::tree::{NodeId, Tree};

    /// Number of edges from `n` up to the root (the root has depth 0).
    pub fn depth(t: &Tree, mut n: NodeId) -> usize {
        let mut d = 0;
        while let Some(p) = t.parent(n) {
            d += 1;
            n = p;
        }
        d
    }

    /// The deepest node that is an ancestor of both `a` and `b`
    /// (a node counts as its own ancestor).
    pub fn lca(t: &Tree, mut a: NodeId, mut b: NodeId) -> NodeId {
        let (mut da, mut db) = (depth(t, a), depth(t, b));
        while da > db {
            a = t.parent(a).unwrap();
            da -= 1;
        }
        while db > da {
            b = t.parent(b).unwrap();
            db -= 1;
        }
        while a != b {
            a = t.parent(a).unwrap();
            b = t.parent(b).unwrap();
        }
        a
    }
}

/// The list layout and read-only methods for exercise 4, complete in the stub
/// file too. Exercise 4 adds the methods that change the list in `list_ops`.
pub mod list {
    /// A handle to one element of a `List`. Only the list creates them.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Handle(pub(crate) u32);

    pub(crate) struct Node<T> {
        pub(crate) value: Option<T>, // None: the slot is on the free list
        pub(crate) prev: Option<u32>,
        pub(crate) next: Option<u32>,
    }

    pub struct List<T> {
        pub(crate) nodes: Vec<Node<T>>,
        pub(crate) free: Vec<u32>,
        pub(crate) head: Option<u32>,
        pub(crate) tail: Option<u32>,
        pub(crate) len: usize,
    }

    impl<T> Default for List<T> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<T> List<T> {
        pub fn new() -> Self {
            List {
                nodes: Vec::new(),
                free: Vec::new(),
                head: None,
                tail: None,
                len: 0,
            }
        }

        pub fn len(&self) -> usize {
            self.len
        }

        pub fn is_empty(&self) -> bool {
            self.len == 0
        }

        /// How many slots the list has allocated, live or free.
        pub fn slots(&self) -> usize {
            self.nodes.len()
        }

        pub fn get(&self, h: Handle) -> Option<&T> {
            self.nodes.get(h.0 as usize)?.value.as_ref()
        }

        /// The elements from front to back.
        pub fn to_vec(&self) -> Vec<&T> {
            let mut out = Vec::with_capacity(self.len);
            let mut cur = self.head;
            while let Some(i) = cur {
                let node = &self.nodes[i as usize];
                out.extend(node.value.as_ref());
                cur = node.next;
            }
            out
        }

        /// The elements from back to front.
        pub fn to_vec_rev(&self) -> Vec<&T> {
            let mut out = Vec::with_capacity(self.len);
            let mut cur = self.tail;
            while let Some(i) = cur {
                let node = &self.nodes[i as usize];
                out.extend(node.value.as_ref());
                cur = node.prev;
            }
            out
        }
    }
}

/// Exercise 4: an index-based doubly linked list with a free list.
pub mod list_ops {
    use super::list::{Handle, List, Node};

    impl<T> List<T> {
        /// Stores a node, reusing a free slot if there is one.
        fn alloc(&mut self, value: T, prev: Option<u32>, next: Option<u32>) -> u32 {
            let node = Node {
                value: Some(value),
                prev,
                next,
            };
            self.len += 1;
            match self.free.pop() {
                Some(i) => {
                    self.nodes[i as usize] = node;
                    i
                }
                None => {
                    self.nodes.push(node);
                    self.nodes.len() as u32 - 1
                }
            }
        }

        pub fn push_front(&mut self, value: T) -> Handle {
            let i = self.alloc(value, None, self.head);
            match self.head {
                Some(h) => self.nodes[h as usize].prev = Some(i),
                None => self.tail = Some(i),
            }
            self.head = Some(i);
            Handle(i)
        }

        pub fn push_back(&mut self, value: T) -> Handle {
            let i = self.alloc(value, self.tail, None);
            match self.tail {
                Some(t) => self.nodes[t as usize].next = Some(i),
                None => self.head = Some(i),
            }
            self.tail = Some(i);
            Handle(i)
        }

        /// Unlinks the element and returns it; `None` if it was already removed.
        /// The slot goes on the free list for the next push.
        pub fn remove(&mut self, h: Handle) -> Option<T> {
            let node = self.nodes.get_mut(h.0 as usize)?;
            let value = node.value.take()?;
            let (prev, next) = (node.prev.take(), node.next.take());
            match prev {
                Some(p) => self.nodes[p as usize].next = next,
                None => self.head = next,
            }
            match next {
                Some(n) => self.nodes[n as usize].prev = prev,
                None => self.tail = prev,
            }
            self.free.push(h.0);
            self.len -= 1;
            Some(value)
        }
    }
}

/// Section 8's generational arena, complete in the stub file too.
/// Exercise 5 adds methods to it in module `gen_ops`.
pub mod gen_arena {
    /// A key into one `GenArena`. Stale once its value is removed.
    /// The fields are `pub(crate)` so `gen_ops` can use them; other crates
    /// still cannot read or forge a key.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Key {
        pub(crate) index: u32,
        pub(crate) generation: u32,
    }

    pub(crate) struct Slot<T> {
        pub(crate) generation: u32,
        pub(crate) value: Option<T>,
    }

    pub struct GenArena<T> {
        pub(crate) slots: Vec<Slot<T>>,
        pub(crate) free: Vec<u32>,
    }

    impl<T> Default for GenArena<T> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<T> GenArena<T> {
        pub fn new() -> Self {
            GenArena {
                slots: Vec::new(),
                free: Vec::new(),
            }
        }

        pub fn insert(&mut self, value: T) -> Key {
            if let Some(index) = self.free.pop() {
                let slot = &mut self.slots[index as usize];
                slot.value = Some(value);
                Key {
                    index,
                    generation: slot.generation,
                }
            } else {
                let index = u32::try_from(self.slots.len()).expect("arena full");
                self.slots.push(Slot {
                    generation: 0,
                    value: Some(value),
                });
                Key {
                    index,
                    generation: 0,
                }
            }
        }

        pub fn get(&self, key: Key) -> Option<&T> {
            let slot = self.slots.get(key.index as usize)?;
            if slot.generation != key.generation {
                return None;
            }
            slot.value.as_ref()
        }

        pub fn get_mut(&mut self, key: Key) -> Option<&mut T> {
            let slot = self.slots.get_mut(key.index as usize)?;
            if slot.generation != key.generation {
                return None;
            }
            slot.value.as_mut()
        }

        pub fn remove(&mut self, key: Key) -> Option<T> {
            let slot = self.slots.get_mut(key.index as usize)?;
            if slot.generation != key.generation {
                return None;
            }
            let value = slot.value.take()?;
            if let Some(next) = slot.generation.checked_add(1) {
                slot.generation = next;
                self.free.push(key.index);
            }
            Some(value)
        }
    }
}

/// Exercise 5: more operations on the generational arena.
pub mod gen_ops {
    use super::gen_arena::{GenArena, Key};

    impl<T> GenArena<T> {
        /// Mutable access to two different live values at once. `None` if either
        /// key is stale or both keys name the same value.
        pub fn get2_mut(&mut self, a: Key, b: Key) -> Option<(&mut T, &mut T)> {
            if self.get(a).is_none() || self.get(b).is_none() {
                return None;
            }
            let [sa, sb] = self
                .slots
                .get_disjoint_mut([a.index as usize, b.index as usize])
                .ok()?;
            Some((sa.value.as_mut()?, sb.value.as_mut()?))
        }

        /// Every live value with its key, in slot order.
        pub fn iter(&self) -> impl Iterator<Item = (Key, &T)> {
            self.slots.iter().enumerate().filter_map(|(i, slot)| {
                let key = Key {
                    index: i as u32,
                    generation: slot.generation,
                };
                Some((key, slot.value.as_ref()?))
            })
        }

        /// Keeps only the values for which `keep` returns true. The others are
        /// removed exactly like `remove` does: their keys go stale and their
        /// slots are reused.
        pub fn retain(&mut self, mut keep: impl FnMut(Key, &mut T) -> bool) {
            for i in 0..self.slots.len() {
                let slot = &mut self.slots[i];
                let key = Key {
                    index: i as u32,
                    generation: slot.generation,
                };
                if let Some(value) = slot.value.as_mut()
                    && !keep(key, value)
                {
                    self.remove(key);
                }
            }
        }
    }
}
