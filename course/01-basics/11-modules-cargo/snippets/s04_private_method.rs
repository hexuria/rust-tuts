// Lesson section 4: methods are private unless marked pub, even on a pub struct
// expect-error: E0624

mod account {
    pub struct Ledger {
        pub entries: Vec<i64>,
    }

    impl Ledger {
        pub fn total(&self) -> i64 {
            self.checked_sum()
        }

        fn checked_sum(&self) -> i64 {
            self.entries.iter().sum()
        }
    }
}

fn main() {
    let l = account::Ledger { entries: vec![5, -2] };
    println!("{}", l.total());
    println!("{}", l.checked_sum()); // error[E0624]: method `checked_sum` is private
}
