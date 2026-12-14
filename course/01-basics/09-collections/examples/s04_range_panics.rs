// Lesson section 4: a range past the end panics; get(range) does not
// Panics with: range end index 9 out of range for slice of length 3
// expect: panic

fn main() {
    let v = vec![1, 2, 3];
    println!("{:?}", v.get(1..9));   // None
    let s = &v[1..9];
    println!("{s:?}");
}
