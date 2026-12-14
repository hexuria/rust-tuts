// Lesson section 8: HashSet and set operations

use std::collections::HashSet;

fn sorted(set: &HashSet<i32>) -> Vec<i32> {
    let mut v: Vec<i32> = set.iter().copied().collect();
    v.sort();                                  // a set has no order: sort to print
    v
}

fn main() {
    let mut a: HashSet<i32> = HashSet::new();
    println!("{} {}", a.insert(1), a.insert(1)); // true false: already there
    a.extend([2, 3, 4]);
    let b: HashSet<i32> = HashSet::from([3, 4, 5, 6]);

    let union: HashSet<i32> = a.union(&b).copied().collect();
    let inter: HashSet<i32> = a.intersection(&b).copied().collect();
    let diff: HashSet<i32> = a.difference(&b).copied().collect();
    let sym: HashSet<i32> = a.symmetric_difference(&b).copied().collect();
    println!("{:?}", sorted(&union));          // [1, 2, 3, 4, 5, 6]
    println!("{:?}", sorted(&inter));          // [3, 4]
    println!("{:?}", sorted(&diff));           // [1, 2]
    println!("{:?}", sorted(&sym));            // [1, 2, 5, 6]

    println!("{}", a.contains(&3));            // true
    println!("{}", inter.is_subset(&a));       // true
    let unique = "mississippi".chars().collect::<HashSet<char>>().len();
    println!("{unique}");                      // 4
}

// expect-stdout:
// true false
// [1, 2, 3, 4, 5, 6]
// [3, 4]
// [1, 2]
// [1, 2, 5, 6]
// true
// true
// 4
