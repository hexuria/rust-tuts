// Lesson section 2: Type safety: units, IDs and argument mix-ups
// expect-error: E0308

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct UserId(u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct OrderId(u64);

fn cancel_order(user: UserId, order: OrderId) {
    println!("{user:?} cancels {order:?}");
}

fn main() {
    let user = UserId(7);
    let order = OrderId(1001);
    cancel_order(order, user);
}
