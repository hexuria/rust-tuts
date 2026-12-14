// Primer: Mental model
// expect-stdout:
// test passing ... ok
// test failing ... FAILED

use std::thread;

fn passing() {
    assert_eq!(2 + 2, 4);
}

fn failing() {
    assert_eq!(2 + 2, 5, "arithmetic is broken");
}

fn main() {
    // Roughly what libtest does: run each test function on a thread of its own
    // and count a panic as a failure. The panic message goes to stderr.
    let tests: [(&str, fn()); 2] = [("passing", passing), ("failing", failing)];
    for (name, test) in tests {
        let ok = thread::spawn(test).join().is_ok();
        println!("test {name} ... {}", if ok { "ok" } else { "FAILED" });
    }
}
