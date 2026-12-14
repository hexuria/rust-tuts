// Lesson section 1: &T, &mut T and the aliasing XOR mutability rule

fn len(s: &String) -> usize { s.len() }  // read-only access
fn bump(n: &mut i32) { *n += 1; }        // write through the reference

fn main() {
    let mut x = 10;
    let r1 = &x;                   // shared borrow
    let r2 = &x;                   // any number may coexist
    println!("{r1} {r2} {}", *r1 + 1); // 10 10 11
    bump(&mut x);                  // exclusive borrow, over when bump returns
    let m = &mut x;
    *m *= 2;                       // * names the target: assign to x, not to m
    println!("{x}");               // 22
    let _ = len(&String::new());
}

// expect-stdout:
// 10 10 11
// 22
