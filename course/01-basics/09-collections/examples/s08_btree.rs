// Lesson section 8: BTreeMap and BTreeSet keep keys sorted

use std::collections::{BTreeMap, BTreeSet};

fn main() {
    let mut scores: BTreeMap<&str, u32> = BTreeMap::new();
    scores.insert("cy", 70);
    scores.insert("al", 90);
    scores.insert("bo", 85);
    println!("{scores:?}");                          // {"al": 90, "bo": 85, "cy": 70}
    println!("{:?}", scores.first_key_value());      // Some(("al", 90))

    let mut temps: BTreeMap<u32, f64> = BTreeMap::new(); // hour -> temperature
    for (h, t) in [(6, 12.5), (9, 15.0), (12, 21.0), (15, 22.5), (18, 17.0)] {
        temps.insert(h, t);
    }
    for (h, t) in temps.range(9..=15) {              // keys from 9 to 15 inclusive
        print!("{h}h={t} ");                         // 9h=15 12h=21 15h=22.5
    }
    println!();

    let set: BTreeSet<char> = "hello world".chars().filter(|c| c.is_alphabetic()).collect();
    println!("{set:?}");                             // {'d', 'e', 'h', 'l', 'o', 'r', 'w'}
    let after_k: Vec<&char> = set.range('k'..).collect();
    println!("{after_k:?}");                         // ['l', 'o', 'r', 'w']
}

// expect-stdout:
// {"al": 90, "bo": 85, "cy": 70}
// Some(("al", 90))
// 9h=15 12h=21 15h=22.5 
// {'d', 'e', 'h', 'l', 'o', 'r', 'w'}
// ['l', 'o', 'r', 'w']
