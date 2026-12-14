// Lesson section 8: Naming conventions and the underscore

fn main() {
    let s = String::from("keep");
    let _ = s;              // no move happens: `_` binds nothing
    println!("{s}");         // fine: prints "keep"

    let t = String::from("gone");
    let _u = t;             // moves t into _u
    // println!("{t}");     // error[E0382]: borrow of moved value: `t`
}

// expect-stdout:
// keep
