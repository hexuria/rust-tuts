// Overview lesson 12: Arenas and index-based graphs (quiz)
// expect-error: E0499

struct Node { score: i32 }

fn main() {
    let mut nodes = vec![Node { score: 10 }, Node { score: 0 }];
    let a = &mut nodes[0];
    let b = &mut nodes[1];
    a.score -= 5;
    b.score += 5;
}
