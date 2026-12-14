// Lesson section 3: Ask and tell

use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread;
use std::time::Duration;

enum Msg {
    Deposit(u64), // tell
    Withdraw(u64, SyncSender<Result<u64, String>>), // ask: the reply can be a Result
    Balance(SyncSender<u64>), // ask
}

#[derive(Clone)]
pub struct Account {
    tx: Sender<Msg>,
}

/// One round trip: make a one-shot reply channel, send, wait.
/// `None` means the actor is gone (it stopped or panicked).
fn ask<T>(tx: &Sender<Msg>, make: impl FnOnce(SyncSender<T>) -> Msg) -> Option<T> {
    let (reply_tx, reply_rx) = mpsc::sync_channel(1); // room for exactly one reply
    tx.send(make(reply_tx)).ok()?;
    reply_rx.recv().ok()
}

impl Account {
    pub fn spawn() -> Account {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut balance = 0u64;
            for msg in rx {
                match msg {
                    Msg::Deposit(n) => balance += n,
                    Msg::Withdraw(n, reply) => {
                        let result = if n <= balance {
                            balance -= n;
                            Ok(balance)
                        } else {
                            Err(format!("insufficient funds: have {balance}, need {n}"))
                        };
                        let _ = reply.send(result);
                    }
                    Msg::Balance(reply) => {
                        let _ = reply.send(balance);
                    }
                }
            }
        });
        Account { tx }
    }

    pub fn deposit(&self, n: u64) -> bool {
        self.tx.send(Msg::Deposit(n)).is_ok() // false only if the actor is gone
    }

    pub fn withdraw(&self, n: u64) -> Option<Result<u64, String>> {
        ask(&self.tx, |reply| Msg::Withdraw(n, reply))
    }

    pub fn balance(&self) -> Option<u64> {
        ask(&self.tx, Msg::Balance) // a tuple variant is a function
    }

    /// An ask that gives up: the caller decides how long it is willing to wait.
    pub fn balance_within(&self, limit: Duration) -> Option<u64> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        self.tx.send(Msg::Balance(reply_tx)).ok()?;
        reply_rx.recv_timeout(limit).ok()
    }
}

fn main() {
    let acct = Account::spawn();
    acct.deposit(100);
    println!("{:?}", acct.withdraw(30));
    println!("{:?}", acct.withdraw(500));
    println!("{:?}", acct.balance());
    println!("{:?}", acct.balance_within(Duration::from_secs(1)));
}

// expect-stdout:
// Some(Ok(70))
// Some(Err("insufficient funds: have 70, need 500"))
// Some(70)
// Some(70)
