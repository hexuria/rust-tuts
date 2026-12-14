// expect-error
// Lesson section 3: Repetition
// With the comma inside the group, every item needs a comma after it:
// `every![1, 2,]` works, `every![1, 2]` does not.

macro_rules! every { ($($x:expr,)*) => { [$($x),*] }; }
fn main() {
    let ok = every![1, 2,];
    let bad = every![1, 2];
    let _ = (ok, bad);
}
