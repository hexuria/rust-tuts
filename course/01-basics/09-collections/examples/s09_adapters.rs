// Lesson section 9: A first look at map, filter and collect

use std::collections::{BTreeMap, HashMap, HashSet};

fn main() {
    let nums = vec![1, 2, 3, 4, 5, 6];

    // map + filter + collect into a Vec
    let even_squares: Vec<i32> = nums.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).collect();
    println!("{even_squares:?}");                   // [4, 16, 36]

    // The same adapters, collected into a String (chars) and a String (&strs)
    let shout: String = "hello".chars().map(|c| c.to_ascii_uppercase()).collect();
    let initials: String = ["Grace", "Ada", "Linus"].iter().map(|n| &n[..1]).collect();
    println!("{shout} {initials}");                 // HELLO GAL

    // Collect (key, value) pairs into a map
    let names = ["ana", "bo", "cyrus"];
    let lens: HashMap<&str, usize> = names.iter().map(|&n| (n, n.len())).collect();
    println!("{}", lens["cyrus"]);                  // 5

    let ages = [31, 25, 47];
    let sorted: BTreeMap<&str, i32> = names.iter().copied().zip(ages).collect();
    println!("{sorted:?}");                         // {"ana": 31, "bo": 25, "cyrus": 47}

    // ... and into a set, to drop duplicates
    let unique: HashSet<char> = "banana".chars().collect();
    println!("{}", unique.len());                   // 3

    // Some adapters end with a single value instead of a collection
    let total: i32 = nums.iter().sum();
    let max = nums.iter().max();
    let any_big = nums.iter().any(|&x| x > 5);
    println!("{total} {max:?} {any_big}");          // 21 Some(6) true
}

// expect-stdout:
// [4, 16, 36]
// HELLO GAL
// 5
// {"ana": 31, "bo": 25, "cyrus": 47}
// 3
// 21 Some(6) true
