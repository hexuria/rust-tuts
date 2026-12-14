// Lesson section 7: Strategy in std (and template method)

use std::cmp::Reverse;

#[derive(Debug)]
struct Order { id: u32, customer: &'static str, cents: u64 }

fn ids(v: &[Order]) -> Vec<u32> { v.iter().map(|o| o.id).collect() }

fn main() {
    let mut orders = vec![
        Order { id: 1, customer: "ann", cents: 1200 },
        Order { id: 2, customer: "bob", cents: 300 },
        Order { id: 3, customer: "ann", cents: 4500 },
        Order { id: 4, customer: "cat", cents: 300 },
    ];

    // Key strategy. Reverse flips any Ord, so this is "largest first".
    orders.sort_by_key(|o| Reverse(o.cents));
    println!("{:?}", ids(&orders)); // [3, 1, 2, 4]  (stable: 2 stays before 4)

    // Comparator strategy, composed with Ordering::then.
    orders.sort_by(|a, b| a.customer.cmp(b.customer).then(a.cents.cmp(&b.cents)));
    println!("{:?}", ids(&orders)); // [1, 3, 2, 4]

    // Search strategies must agree with the sort order.
    orders.sort_by_key(|o| o.cents);
    println!("{:?}", ids(&orders)); // [2, 4, 1, 3]
    println!("{:?}", orders.binary_search_by(|o| o.cents.cmp(&1200)));  // Ok(2)
    println!("{:?}", orders.binary_search_by_key(&1000, |o| o.cents));  // Err(2)
    println!("{:?}", orders.iter().max_by_key(|o| o.cents).map(|o| o.id)); // Some(3)
}

// expect-stdout:
// [3, 1, 2, 4]
// [1, 3, 2, 4]
// [2, 4, 1, 3]
// Ok(2)
// Err(2)
// Some(3)
