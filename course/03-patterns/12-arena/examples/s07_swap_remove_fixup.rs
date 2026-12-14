// Lesson section 7: Deleting nodes

struct Graph {
    names: Vec<&'static str>,
    adj: Vec<Vec<usize>>,
}

impl Graph {
    /// Removes `id` in O(nodes + edges) and keeps storage dense.
    /// Returns the old index of the node that moved into `id`, if any,
    /// so the caller can fix up ids it keeps elsewhere.
    fn remove(&mut self, id: usize) -> Option<usize> {
        let last = self.names.len() - 1;
        for list in &mut self.adj {
            list.retain(|&m| m != id);
            for m in list.iter_mut() {
                if *m == last {
                    *m = id; // edges into the moved node follow it
                }
            }
        }
        self.names.swap_remove(id);
        self.adj.swap_remove(id);
        (id != last).then_some(last)
    }
}

fn main() {
    let mut g = Graph {
        names: vec!["a", "b", "c", "d"],
        adj: vec![vec![1, 3], vec![2], vec![3], vec![0]],
    };
    let moved = g.remove(1);
    println!("moved: {moved:?}");
    for (i, list) in g.adj.iter().enumerate() {
        let targets: Vec<&str> = list.iter().map(|&m| g.names[m]).collect();
        println!("{} -> {:?}", g.names[i], targets);
    }
}

// expect-stdout:
// moved: Some(3)
// a -> ["d"]
// d -> ["a"]
// c -> ["d"]
