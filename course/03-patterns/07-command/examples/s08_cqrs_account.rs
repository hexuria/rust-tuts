// Lesson section 8: Choosing a shape, and the command pattern in the wild
// CQRS: command enum, event enum, handle and apply.

#[derive(Debug)]
enum AccountCmd {
    Open { owner: String },
    Deposit(u64),
    Withdraw(u64),
}

#[derive(Debug, Clone, PartialEq)]
enum Event {
    Opened { owner: String },
    Deposited(u64),
    Withdrew(u64),
}

#[derive(Debug, Default, PartialEq)]
struct Account {
    owner: Option<String>,
    balance: u64,
}

impl Account {
    /// Validate a command. Never mutates: it only decides what happened.
    fn handle(&self, cmd: AccountCmd) -> Result<Vec<Event>, String> {
        match (cmd, &self.owner) {
            (AccountCmd::Open { owner }, None) => Ok(vec![Event::Opened { owner }]),
            (AccountCmd::Open { .. }, Some(_)) => Err("already open".into()),
            (_, None) => Err("account not open".into()),
            (AccountCmd::Deposit(n), Some(_)) => Ok(vec![Event::Deposited(n)]),
            (AccountCmd::Withdraw(n), Some(_)) if n > self.balance => {
                Err(format!("insufficient funds: {} < {n}", self.balance))
            }
            (AccountCmd::Withdraw(n), Some(_)) => Ok(vec![Event::Withdrew(n)]),
        }
    }

    /// Fold one event into state. Cannot fail: events are facts.
    fn apply(&mut self, e: &Event) {
        match e {
            Event::Opened { owner } => self.owner = Some(owner.clone()),
            Event::Deposited(n) => self.balance += n,
            Event::Withdrew(n) => self.balance -= n,
        }
    }
}

fn main() {
    let mut acct = Account::default();
    let mut log: Vec<Event> = Vec::new();
    let cmds = vec![
        AccountCmd::Deposit(5),
        AccountCmd::Open { owner: "alice".into() },
        AccountCmd::Deposit(50),
        AccountCmd::Withdraw(80),
        AccountCmd::Withdraw(30),
    ];
    for cmd in cmds {
        match acct.handle(cmd) {
            Ok(events) => {
                for e in &events {
                    acct.apply(e);
                }
                log.extend(events);
            }
            Err(why) => println!("rejected: {why}"),
        }
    }
    println!("balance {} after {} events", acct.balance, log.len());

    let mut rebuilt = Account::default();
    for e in &log {
        rebuilt.apply(e);
    }
    assert_eq!(rebuilt, acct);
    println!("rebuilt from log: {:?}", rebuilt);
}

// expect-stdout:
// rejected: account not open
// rejected: insufficient funds: 50 < 80
// balance 20 after 3 events
// rebuilt from log: Account { owner: Some("alice"), balance: 20 }
