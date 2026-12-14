// Lesson section 3: with an inferred type, `let q = p;` moves the &mut
// (this is also version (A) of the section 3 quiz)
// expect-error: E0382

fn main() {
    let mut a = 1;
    let p = &mut a;
    let q = p;               // inferred type: p is MOVED into q
    *q += 1;
    *p += 1;               // error[E0382]: use of moved value: `p`
}
