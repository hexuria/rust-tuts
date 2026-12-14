// Lesson section 4: Adjacency lists, edge lists and CSR

fn main() {
    let n = 4;
    // 1. Edge list: just the pairs. Cheap to build, append and sort.
    let edges: Vec<(u32, u32)> = vec![(0, 1), (0, 2), (1, 2), (2, 3), (3, 0)];

    // 2. Adjacency list: one Vec of out-neighbours per node.
    let mut adj: Vec<Vec<u32>> = vec![Vec::new(); n];
    for &(from, to) in &edges {
        adj[from as usize].push(to);
    }

    // 3. CSR (compressed sparse row): all targets in one Vec,
    //    node i's neighbours are targets[offsets[i]..offsets[i + 1]].
    let mut offsets = vec![0usize; n + 1];
    for &(from, _) in &edges {
        offsets[from as usize + 1] += 1;
    }
    for i in 0..n {
        offsets[i + 1] += offsets[i];
    }
    let mut fill = offsets.clone();
    let mut targets = vec![0u32; edges.len()];
    for &(from, to) in &edges {
        targets[fill[from as usize]] = to;
        fill[from as usize] += 1;
    }

    // The same question three ways: who does node 0 point to?
    let from_list: Vec<u32> = edges.iter().filter(|e| e.0 == 0).map(|e| e.1).collect();
    println!("edge list: {from_list:?}");
    println!("adjacency: {:?}", adj[0]);
    println!("csr:       {:?}", &targets[offsets[0]..offsets[1]]);
    println!("offsets {offsets:?} targets {targets:?}");
}

// expect-stdout:
// edge list: [1, 2]
// adjacency: [1, 2]
// csr:       [1, 2]
// offsets [0, 2, 3, 4, 5] targets [1, 2, 2, 3, 0]
