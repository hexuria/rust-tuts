// Lesson section 7: Vec owns its elements. Ways to get an element out.

fn main() {
    let mut names = vec![String::from("x"), String::from("y"), String::from("z")];

    let r0 = &names[0];                        // just read it: borrow
    println!("{r0}");
    let c0 = names[0].clone();                 // need an owned copy: clone
    let t1 = std::mem::take(&mut names[1]);  // take it, leave String::default() ("")
    let r = names.remove(0);                  // take it out, shift the rest: O(n)
    // names.swap_remove(i)   take it out, move the last into the gap: O(1)
    // names.pop()            take the last: Option<String>
    // for s in names { .. }  consume the whole Vec
    println!("{c0} {t1} {r} {:?}", names);     // x y x ["", "z"]

    // For Copy elements, indexing copies the value out:
    let v = vec![1, 2, 3];
    let first = v[0];
    println!("{first}");
}

// expect-stdout:
// x
// x y x ["", "z"]
// 1
