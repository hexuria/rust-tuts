// Lesson section 3: Borrowing two nodes at once
// expect-error: E0499

struct Account {
    balance: i64,
}

fn main() {
    let mut accounts = vec![Account { balance: 100 }, Account { balance: 5 }];
    let from = &mut accounts[0];
    let to = &mut accounts[1];
    from.balance -= 30;
    to.balance += 30;
}
