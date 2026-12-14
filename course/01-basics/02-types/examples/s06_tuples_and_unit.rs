// Lesson section 6: Tuples, unit, arrays and slices

fn main() {
    let t: (i32, f64, &str) = (1, 2.0, "three");
    let (a, b, c) = t;           // destructuring
    let (first, _, _) = t;       // ignore parts with _
    println!("{} {:?}", t.2, t);   // three (1, 2.0, "three")

    let one = (5,);              // a 1-tuple: the trailing comma is required
    let not_a_tuple = (5);       // just a parenthesised i32 (rustc warns: unused_parens)
    println!("{}", (1, 'z') < (2, 'a'));   // true: comparison is lexicographic

    let u: () = ();              // unit: the empty tuple, size 0
    fn f() {}                     // same as fn f() -> ()
    let r = f();                  // r: ()
    let e = { 5; };               // a block ending in a statement has value ()
    println!("{:?} {:?} {}", r, e, std::mem::size_of::<()>());   // () () 0
}

// expect-stdout:
// three (1, 2.0, "three")
// true
// () () 0
