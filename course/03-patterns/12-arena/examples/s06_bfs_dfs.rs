// Lesson section 6: Graph algorithms over indices

use std::collections::VecDeque;

/// Breadth-first: visit order and hop distance from `start` (None = unreachable).
fn bfs(adj: &[Vec<usize>], start: usize) -> (Vec<usize>, Vec<Option<u32>>) {
    let mut dist = vec![None; adj.len()];
    let mut order = Vec::new();
    let mut queue = VecDeque::from([start]);
    dist[start] = Some(0);
    while let Some(n) = queue.pop_front() {
        order.push(n);
        for &m in &adj[n] {
            if dist[m].is_none() {
                dist[m] = Some(dist[n].unwrap() + 1);
                queue.push_back(m);
            }
        }
    }
    (order, dist)
}

/// Depth-first preorder with an explicit stack, matching the recursive order.
fn dfs(adj: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut seen = vec![false; adj.len()];
    let mut order = Vec::new();
    let mut stack = vec![start];
    while let Some(n) = stack.pop() {
        if seen[n] {
            continue;
        }
        seen[n] = true;
        order.push(n);
        // Push in reverse so the first neighbour is popped first.
        for &m in adj[n].iter().rev() {
            if !seen[m] {
                stack.push(m);
            }
        }
    }
    order
}

fn main() {
    //   0 -> 1 -> 3 -> 5
    //   |    |
    //   v    v
    //   2 -> 4        6 (isolated)
    let adj = vec![vec![1, 2], vec![3, 4], vec![4], vec![5], vec![], vec![], vec![]];
    let (order, dist) = bfs(&adj, 0);
    println!("bfs   {order:?}");
    println!("dist  {dist:?}");
    println!("dfs   {:?}", dfs(&adj, 0));
}

// expect-stdout:
// bfs   [0, 1, 2, 3, 4, 5]
// dist  [Some(0), Some(1), Some(1), Some(2), Some(2), Some(3), None]
// dfs   [0, 1, 3, 5, 4, 2]
