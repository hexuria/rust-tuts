//! Tests for the arena exercises. They fail (todo panic) on the stubs and
//! pass on the reference solutions:
//! `cargo test -p patterns-12-arena` / `cargo test -p patterns-12-arena --features solutions`.

use patterns_12_arena::exercises::*;

use graph::{Graph, NodeId};

fn ids(v: &[u32]) -> Vec<NodeId> {
    v.iter().copied().map(NodeId).collect()
}

// Exercise 1

#[test]
fn ex1_path_to_self_and_neighbour() {
    let g = Graph::with_edges(3, &[(0, 1), (1, 2)]);
    assert_eq!(
        path::shortest_path(&g, NodeId(1), NodeId(1)),
        Some(ids(&[1]))
    );
    assert_eq!(
        path::shortest_path(&g, NodeId(0), NodeId(1)),
        Some(ids(&[0, 1]))
    );
    assert_eq!(
        path::shortest_path(&g, NodeId(0), NodeId(2)),
        Some(ids(&[0, 1, 2]))
    );
}

#[test]
fn ex1_prefers_fewest_edges() {
    // 0 -> 1 -> 2 -> 3 -> 5 is long; 0 -> 4 -> 5 is short.
    let g = Graph::with_edges(6, &[(0, 1), (1, 2), (2, 3), (3, 5), (0, 4), (4, 5)]);
    assert_eq!(
        path::shortest_path(&g, NodeId(0), NodeId(5)),
        Some(ids(&[0, 4, 5]))
    );
}

#[test]
fn ex1_ties_follow_insertion_order() {
    let g = Graph::with_edges(4, &[(0, 2), (0, 1), (1, 3), (2, 3)]);
    assert_eq!(
        path::shortest_path(&g, NodeId(0), NodeId(3)),
        Some(ids(&[0, 2, 3]))
    );
}

#[test]
fn ex1_unreachable_and_cycles() {
    let g = Graph::with_edges(4, &[(0, 1), (1, 0), (2, 3)]);
    assert_eq!(path::shortest_path(&g, NodeId(0), NodeId(3)), None);
    assert_eq!(path::shortest_path(&g, NodeId(3), NodeId(2)), None);
    assert_eq!(
        path::shortest_path(&g, NodeId(1), NodeId(0)),
        Some(ids(&[1, 0]))
    );
}

// Exercise 2

#[test]
fn ex2_orders_a_dag_deterministically() {
    // 3 -> 1, 2 -> 1, 1 -> 0, 4 isolated
    let g = Graph::with_edges(5, &[(3, 1), (2, 1), (1, 0)]);
    assert_eq!(topo::topo_sort(&g), Ok(ids(&[2, 3, 1, 0, 4])));
}

#[test]
fn ex2_smallest_ready_node_first() {
    let g = Graph::with_edges(6, &[(5, 2), (5, 0), (4, 0), (4, 1), (2, 3), (3, 1)]);
    let order = topo::topo_sort(&g).unwrap();
    assert_eq!(order, ids(&[4, 5, 0, 2, 3, 1]));
    // every edge points forward
    let pos = |n: NodeId| order.iter().position(|&m| m == n).unwrap();
    for n in g.nodes() {
        for &m in g.neighbors(n) {
            assert!(pos(n) < pos(m));
        }
    }
}

#[test]
fn ex2_empty_graph() {
    assert_eq!(topo::topo_sort(&Graph::new()), Ok(vec![]));
}

#[test]
fn ex2_cycle_is_an_error() {
    // 0 -> 1 -> 2 -> 1 (cycle), 2 -> 3 (downstream), 4 free
    let g = Graph::with_edges(5, &[(0, 1), (1, 2), (2, 1), (2, 3)]);
    assert_eq!(
        topo::topo_sort(&g),
        Err(topo::Cycle {
            stuck: ids(&[1, 2, 3])
        })
    );
    let self_loop = Graph::with_edges(2, &[(1, 1)]);
    assert_eq!(
        topo::topo_sort(&self_loop),
        Err(topo::Cycle { stuck: ids(&[1]) })
    );
}

// Exercise 3

fn sample_tree() -> (tree::Tree, Vec<tree::NodeId>) {
    //        0
    //      /   \
    //     1     2
    //    / \     \
    //   3   4     5
    //   |
    //   6
    let mut t = tree::Tree::new();
    let r = t.root();
    let n1 = t.add_child(r);
    let n2 = t.add_child(r);
    let n3 = t.add_child(n1);
    let n4 = t.add_child(n1);
    let n5 = t.add_child(n2);
    let n6 = t.add_child(n3);
    (t, vec![r, n1, n2, n3, n4, n5, n6])
}

#[test]
fn ex3_depth() {
    let (t, n) = sample_tree();
    assert_eq!(lca::depth(&t, n[0]), 0);
    assert_eq!(lca::depth(&t, n[2]), 1);
    assert_eq!(lca::depth(&t, n[6]), 3);
}

#[test]
fn ex3_lca() {
    let (t, n) = sample_tree();
    assert_eq!(lca::lca(&t, n[3], n[4]), n[1]);
    assert_eq!(lca::lca(&t, n[6], n[4]), n[1]);
    assert_eq!(lca::lca(&t, n[6], n[5]), n[0]);
    assert_eq!(lca::lca(&t, n[2], n[5]), n[2]); // an ancestor of the other
    assert_eq!(lca::lca(&t, n[6], n[6]), n[6]);
    assert_eq!(lca::lca(&t, n[0], n[6]), n[0]);
}

// Exercise 4

#[test]
fn ex4_push_both_ends() {
    let mut l = list::List::new();
    assert!(l.is_empty());
    l.push_back(2);
    l.push_front(1);
    l.push_back(3);
    assert_eq!(l.len(), 3);
    assert_eq!(l.to_vec(), [&1, &2, &3]);
    assert_eq!(l.to_vec_rev(), [&3, &2, &1]);
}

#[test]
fn ex4_remove_middle_and_ends() {
    let mut l = list::List::new();
    let a = l.push_back('a');
    let b = l.push_back('b');
    let c = l.push_back('c');
    let d = l.push_back('d');
    assert_eq!(l.remove(b), Some('b'));
    assert_eq!(l.to_vec(), [&'a', &'c', &'d']);
    assert_eq!(l.remove(a), Some('a'));
    assert_eq!(l.remove(d), Some('d'));
    assert_eq!(l.to_vec(), [&'c']);
    assert_eq!(l.to_vec_rev(), [&'c']);
    assert_eq!(l.remove(b), None); // already gone
    assert_eq!(l.get(c), Some(&'c'));
    assert_eq!(l.remove(c), Some('c'));
    assert!(l.is_empty());
    assert!(l.to_vec().is_empty() && l.to_vec_rev().is_empty());
    l.push_front('z');
    assert_eq!(l.to_vec(), [&'z']);
}

#[test]
fn ex4_free_slots_are_reused() {
    let mut l = list::List::new();
    let a = l.push_back(10);
    l.push_back(20);
    l.remove(a);
    assert_eq!(l.get(a), None);
    let c = l.push_front(30);
    assert_eq!(l.slots(), 2, "the freed slot should be reused");
    assert_eq!(l.to_vec(), [&30, &20]);
    // A plain index handle cannot tell the difference: this is the ABA problem.
    assert_eq!(c, a);
    assert_eq!(l.get(a), Some(&30));
}

// Exercise 5

#[test]
fn ex5_two_values_mutably() {
    let mut arena = gen_arena::GenArena::new();
    let a = arena.insert(String::from("a"));
    let b = arena.insert(String::from("b"));
    if let Some((x, y)) = arena.get2_mut(a, b) {
        std::mem::swap(x, y);
    }
    assert_eq!(arena.get(a).map(String::as_str), Some("b"));
    assert_eq!(arena.get(b).map(String::as_str), Some("a"));
    assert!(arena.get2_mut(a, a).is_none());
    arena.remove(b);
    assert!(arena.get2_mut(a, b).is_none());
    assert!(arena.get2_mut(b, a).is_none());
}

#[test]
fn ex5_get2_mut_rejects_a_stale_key_to_a_reused_slot() {
    let mut arena = gen_arena::GenArena::new();
    let a = arena.insert(1);
    let old = arena.insert(2);
    arena.remove(old);
    let new = arena.insert(3); // same slot as `old`
    assert!(arena.get2_mut(a, old).is_none());
    let (x, y) = arena.get2_mut(a, new).unwrap();
    *x += *y;
    assert_eq!(arena.get(a), Some(&4));
}

#[test]
fn ex5_iter_in_slot_order() {
    let mut arena = gen_arena::GenArena::new();
    let k: Vec<_> = (0..4).map(|i| arena.insert(i * 10)).collect();
    arena.remove(k[1]);
    let k4 = arena.insert(99); // into slot 1, new generation
    let got: Vec<_> = arena.iter().collect();
    assert_eq!(got, [(k[0], &0), (k4, &99), (k[2], &20), (k[3], &30)]);
    for (key, value) in arena.iter() {
        assert_eq!(arena.get(key), Some(value));
    }
    assert!(gen_arena::GenArena::<u8>::default().iter().next().is_none());
}

#[test]
fn ex5_retain_removes_like_remove() {
    let mut arena = gen_arena::GenArena::new();
    let keys: Vec<_> = (1..=6).map(|i| arena.insert(i)).collect();
    arena.retain(|_, v| {
        *v *= 10;
        *v % 20 == 0
    });
    let left: Vec<i32> = arena.iter().map(|(_, v)| *v).collect();
    assert_eq!(left, [20, 40, 60]);
    assert_eq!(arena.get(keys[0]), None); // removed: stale
    assert_eq!(arena.get(keys[1]), Some(&20));
    let reused = arena.insert(7);
    assert_eq!(arena.get(keys[4]), None);
    assert_eq!(arena.get(reused), Some(&7));
    assert_eq!(arena.iter().count(), 4, "a freed slot was reused");
}
