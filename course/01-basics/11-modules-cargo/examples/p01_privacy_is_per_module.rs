// Primer: Mental model
// expect-stdout:
// 60

mod bank {
    pub struct Account {
        balance: u64, // private to the module `bank`, not to the type
    }

    pub struct Auditor;

    impl Auditor {
        // Another type in the same module may read and even build Account.
        pub fn open_with(cents: u64) -> Account {
            Account { balance: cents }
        }

        pub fn inspect(a: &Account) -> u64 {
            a.balance
        }
    }
}

fn main() {
    let a = bank::Auditor::open_with(60);
    println!("{}", bank::Auditor::inspect(&a)); // 60
}
