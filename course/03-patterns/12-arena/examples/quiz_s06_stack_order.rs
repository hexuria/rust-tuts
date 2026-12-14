// Lesson section 6: Graph algorithms over indices

fn main() {
    let adj: Vec<Vec<usize>> = vec![vec![1, 2], vec![3], vec![3], vec![]];
    let mut seen = vec![false; adj.len()];
    let mut stack = vec![0];
    let mut order = Vec::new();
    while let Some(n) = stack.pop() {
        if seen[n] {
            continue;
        }
        seen[n] = true;
        order.push(n);
        for &m in &adj[n] {
            stack.push(m);
        }
    }
    println!("{order:?}");
}

// expect-stdout:
// [0, 2, 3, 1]
