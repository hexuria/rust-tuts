// Lesson section 2: the fixes for pushing while borrowed

fn main() {
    let mut v = vec![1, 2, 3];
    let first = v[0];          // copy the i32 out: no borrow is kept
    v.push(4);
    println!("{first} {v:?}"); // 1 [1, 2, 3, 4]

    let mut names = vec![String::from("ana")];
    let len = names[0].len();  // use the borrow, then let it end
    names.push(String::from("bo"));
    println!("{len} {names:?}"); // 3 ["ana", "bo"]
}

// expect-stdout:
// 1 [1, 2, 3, 4]
// 3 ["ana", "bo"]
