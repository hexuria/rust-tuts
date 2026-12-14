// Lesson section 7: Strategy in std (and template method)
// expect-error

struct Order { customer: String, cents: u64 }
fn main() {
    let mut orders = vec![
        Order { customer: "bob".into(), cents: 300 },
        Order { customer: "ann".into(), cents: 1200 },
    ];
    orders.sort_by_key(|o| &o.customer);
    println!("{}", orders[0].customer);
}
