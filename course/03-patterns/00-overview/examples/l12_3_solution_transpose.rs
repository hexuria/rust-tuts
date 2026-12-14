// Overview lesson 12: Arenas and index-based graphs (exercise solution)

fn transpose(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut rev = vec![Vec::new(); adj.len()];
    for (from, targets) in adj.iter().enumerate() {
        for &to in targets {
            rev[to].push(from);
        }
    }
    rev
}

fn main() {
    let adj = vec![vec![1, 2], vec![2], vec![0]];
    assert_eq!(transpose(&adj), vec![vec![2], vec![0], vec![0, 1]]);
    assert_eq!(transpose(&transpose(&adj)), adj);
    assert!(transpose(&[]).is_empty());
    println!("ok");
}

// expect-stdout:
// ok
