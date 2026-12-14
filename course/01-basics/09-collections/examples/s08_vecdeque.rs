// Lesson section 8: VecDeque as a queue

use std::collections::VecDeque;

fn main() {
    let mut queue: VecDeque<&str> = VecDeque::new();
    queue.push_back("ana");                  // join at the back
    queue.push_back("bo");
    queue.push_back("cy");
    queue.push_front("vip");                 // cut in at the front
    println!("{queue:?}");                   // ["vip", "ana", "bo", "cy"]

    while let Some(next) = queue.pop_front() { // serve from the front, O(1)
        print!("{next} ");                   // vip ana bo cy
    }
    println!();

    // Keep only the last 3 readings
    let mut last3: VecDeque<i32> = VecDeque::with_capacity(3);
    for reading in [5, 7, 9, 11, 13] {
        if last3.len() == 3 {
            last3.pop_front();
        }
        last3.push_back(reading);
    }
    println!("{last3:?} {:?}", last3.front()); // [9, 11, 13] Some(9)
    let as_vec: Vec<i32> = last3.into_iter().collect();
    println!("{as_vec:?}");                  // [9, 11, 13]
}

// expect-stdout:
// ["vip", "ana", "bo", "cy"]
// vip ana bo cy 
// [9, 11, 13] Some(9)
// [9, 11, 13]
