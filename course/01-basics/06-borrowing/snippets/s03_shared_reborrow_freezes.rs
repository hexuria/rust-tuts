// Lesson section 3: a shared reborrow `&*m` makes `m` read-only while it is live
// expect-error: E0502

fn main() {
    let mut s = String::from("hi");
    let m = &mut s;
    let shared = &*m;
    m.push('!');         // error[E0502]: cannot borrow `*m` as mutable because
    println!("{shared}"); //   it is also borrowed as immutable
}
