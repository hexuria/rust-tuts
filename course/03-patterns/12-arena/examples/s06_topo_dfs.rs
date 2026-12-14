// Lesson section 6: Graph algorithms over indices

#[derive(Clone, Copy, PartialEq)]
enum Mark {
    New,
    Active, // on the current DFS path
    Done,
}

/// Topological order (every edge points forward), or the nodes of one cycle.
fn topo_sort(adj: &[Vec<usize>]) -> Result<Vec<usize>, Vec<usize>> {
    fn visit(
        n: usize,
        adj: &[Vec<usize>],
        mark: &mut [Mark],
        path: &mut Vec<usize>,
        out: &mut Vec<usize>,
    ) -> Result<(), Vec<usize>> {
        match mark[n] {
            Mark::Done => return Ok(()),
            Mark::Active => {
                // Back edge: the cycle is the path from n's first visit to here.
                let start = path.iter().position(|&m| m == n).unwrap();
                return Err(path[start..].to_vec());
            }
            Mark::New => {}
        }
        mark[n] = Mark::Active;
        path.push(n);
        for &m in &adj[n] {
            visit(m, adj, mark, path, out)?;
        }
        path.pop();
        mark[n] = Mark::Done;
        out.push(n); // postorder: n after everything it depends on
        Ok(())
    }

    let mut mark = vec![Mark::New; adj.len()];
    let (mut path, mut out) = (Vec::new(), Vec::new());
    for n in 0..adj.len() {
        visit(n, adj, &mut mark, &mut path, &mut out)?;
    }
    out.reverse();
    Ok(out)
}

fn main() {
    let names = ["fetch", "compile", "test", "package", "deploy"];
    // Edge a -> b means "a must run before b".
    let mut adj = vec![vec![1], vec![2, 3], vec![4], vec![4], vec![]];
    let show = |ids: &[usize]| ids.iter().map(|&i| names[i]).collect::<Vec<_>>().join(" -> ");

    match topo_sort(&adj) {
        Ok(order) => println!("order: {}", show(&order)),
        Err(cycle) => println!("cycle: {}", show(&cycle)),
    }
    adj[4].push(1); // deploy -> compile closes a loop
    match topo_sort(&adj) {
        Ok(order) => println!("order: {}", show(&order)),
        Err(cycle) => println!("cycle: {}", show(&cycle)),
    }
}

// expect-stdout:
// order: fetch -> compile -> package -> test -> deploy
// cycle: compile -> test -> deploy
