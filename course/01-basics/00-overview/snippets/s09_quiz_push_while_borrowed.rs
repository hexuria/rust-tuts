// Overview section 9: Collections (quiz: push while a reference into the Vec is alive)
// expect-error: E0502

fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
