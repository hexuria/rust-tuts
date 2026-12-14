// Lesson section 6: Closures and `move`
// The thread is joined before printing, so the output is deterministic.

fn main() {
    let data = vec![1, 2, 3];
    let h = std::thread::spawn(move || data.iter().sum::<i32>());
    println!("{}", h.join().unwrap());   // 6
    // Without `move`: error[E0373]: closure may outlive the current function,
    // but it borrows `data`, which is owned by the current function

    let msg = String::from("bye");
    let f = move || msg.len();     // msg moved into the closure, only read inside
    println!("{} {}", f(), f());   // 3 3: still Fn, callable many times
    // println!("{msg}");  // error[E0382]: borrow of moved value: `msg`

    let s = String::from("x");
    let c = move || s;               // body moves s OUT: closure is only FnOnce
    let a = c();
    // let b = c();  // error[E0382]: use of moved value: `c`
    //   closure cannot be invoked more than once because it moves the variable `s`
    println!("{a}");
}

// expect-stdout:
// 6
// 3 3
// x
