// Lesson section 2: pushing to a vector while iterating over it
// expect-error: E0502

fn main() {
    let mut v = vec![1, 2, 3];
    for x in &v {             // immutable borrow, live for the whole loop
        if *x == 2 {
            v.push(*x);         // error[E0502]: cannot borrow `v` as mutable
        }                       //   because it is also borrowed as immutable
    }
}
