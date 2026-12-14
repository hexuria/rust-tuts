// Lesson section 2: Type safety: units, IDs and argument mix-ups

type UserId = u64;
type OrderId = u64;

fn describe(user: UserId, order: OrderId) -> String {
    format!("user {user} cancels order {order}")
}

fn main() {
    let user: UserId = 7;
    let order: OrderId = 1001;
    println!("{}", describe(order, user));
}

// expect-stdout:
// user 1001 cancels order 7
