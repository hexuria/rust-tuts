// Lesson section 3: you can't move out of a reference
// expect-error: E0507

fn take(v: &mut Vec<i32>) -> Vec<i32> { *v }

fn main() {
    let mut v = vec![1];
    take(&mut v);
}
