// Lesson section 4: Adjacency lists, edge lists and CSR

fn main() {
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); 3];
    let mut add_undirected = |a: usize, b: usize| {
        adj[a].push(b);
        adj[b].push(a);
    };
    add_undirected(0, 1);
    add_undirected(1, 2);
    add_undirected(2, 2); // a self-loop
    let total: usize = adj.iter().map(Vec::len).sum();
    println!("{} {}", total, adj[2].len());
}

// expect-stdout:
// 6 3
