// Lesson section 6: The Iterator trait and laziness
// expect-warning: unused `Map` that must be used

fn main() {
    let v = vec![1, 2, 3];
    v.iter().map(|x| x * 2);
    // warning: unused `Map` that must be used
    // note: iterators are lazy and do nothing unless consumed
}
