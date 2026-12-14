// Lesson section 1 pitfall: forgetting `*` when assigning through &mut
// expect-error: E0368

fn bump(n: &mut i32) { n += 1; }

fn main() {
    let mut x = 1;
    bump(&mut x);
}
