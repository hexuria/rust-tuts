// Lesson section 6: RefCell: borrow checking at runtime

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Account {
    balance: i64,
}

struct Wallet {
    owner: &'static str,
    account: Rc<RefCell<Account>>,
}

fn main() {
    let shared = Rc::new(RefCell::new(Account { balance: 100 }));
    let alice = Wallet { owner: "alice", account: Rc::clone(&shared) };
    let bob = Wallet { owner: "bob", account: Rc::clone(&shared) };

    alice.account.borrow_mut().balance -= 30;
    bob.account.borrow_mut().balance += 5;

    println!("{} and {} see {:?}", alice.owner, bob.owner, shared.borrow());
    println!("owners: {}", Rc::strong_count(&shared));
}

// expect-stdout:
// alice and bob see Account { balance: 75 }
// owners: 3
