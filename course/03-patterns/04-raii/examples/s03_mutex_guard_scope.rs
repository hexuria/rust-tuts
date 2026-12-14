// Lesson section 3: Guards: a lifetime that is also a permission

use std::sync::Mutex;

fn main() {
    let m = Mutex::new(vec![1, 2, 3]);
    {
        let mut g = m.lock().unwrap(); // MutexGuard<Vec<i32>>
        g.push(4); // DerefMut gives &mut Vec<i32>
        println!("locked: {}", m.try_lock().is_err()); // locked: true
    } // g dropped: unlocked
    println!("locked: {}", m.try_lock().is_err()); // locked: false

    m.lock().unwrap().push(5); // temporary guard, unlocked at the ';'
    let len = m.lock().unwrap().len(); // same: only len survives
    println!("len {len}"); // len 5

    let g = m.lock().unwrap();
    let first = g[0];
    drop(g); // end the critical section early
    println!("{first} {}", m.try_lock().is_ok()); // 1 true
}

// expect-stdout:
// locked: true
// locked: false
// len 5
// 1 true
