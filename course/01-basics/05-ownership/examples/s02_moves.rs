// Lesson section 2: Move semantics: assignment, calls, returns

fn takes(s: String) -> usize { s.len() }           // s dropped at the end of takes
fn gives() -> String { String::from("fresh") }       // ownership moves out to the caller
fn takes_and_gives(mut s: String) -> String {
    s.push('!');
    s                                                   // handed back
}

fn main() {
    let s1 = String::from("hi");
    let s2 = s1;                 // 1. assignment: s1 moved into s2
    let n = takes(s2);           // 2. call: s2 moved into the parameter
    let g = gives();              // 3. return: the caller becomes the owner
    let g = takes_and_gives(g);  // move in, move back out (rebinding with shadowing)
    println!("{n} {g}");         // 2 fresh!
    // println!("{s1}");  // error[E0382]: borrow of moved value: `s1`
}

// expect-stdout:
// 2 fresh!
