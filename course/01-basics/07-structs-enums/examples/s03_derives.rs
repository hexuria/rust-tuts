// Lesson section 3: derives and Debug formatting
// (the dbg! line writes to stderr, so it is not part of the checked stdout)

#[derive(Debug, Clone, PartialEq, Default)]
struct Counter { name: String, count: u32 }

fn main() {
    let c = Counter { name: "hits".into(), count: 2 };
    let d = c.clone();            // Clone: explicit deep copy
    println!("{}", c == d);         // PartialEq: true (every field equal)
    println!("{:?}", c);           // Counter { name: "hits", count: 2 }
    println!("{:#?}", c);          // pretty-printed, one field per line:
    // Counter {
    //     name: "hits",
    //     count: 2,
    // }
    println!("{:?}", Counter::default()); // Counter { name: "", count: 0 }
    let v = dbg!(c.count + 1);     // prints "[src/main.rs:L:C] c.count + 1 = 3" to stderr, returns 3
    assert_eq!(v, 3);
}

// expect-stdout:
// true
// Counter { name: "hits", count: 2 }
// Counter {
//     name: "hits",
//     count: 2,
// }
// Counter { name: "", count: 0 }
