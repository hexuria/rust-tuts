// Lesson section 3: Borrowing two nodes at once

struct Graph {
    edges: Vec<Vec<usize>>, // structure
    score: Vec<u32>,        // data, one entry per node
}

fn main() {
    let mut g = Graph { edges: vec![vec![1, 2], vec![2], vec![]], score: vec![0; 3] };

    // Borrowing two different fields is fine: the compiler sees they are disjoint.
    for &t in &g.edges[0] {
        g.score[t] += 1;
    }

    // With everything in one Vec<Node>, copy the (cheap) ids out first.
    let targets = g.edges[1].clone();
    for t in targets {
        g.score[t] += 10;
    }

    println!("{:?}", g.score);
}

// expect-stdout:
// [0, 1, 11]
