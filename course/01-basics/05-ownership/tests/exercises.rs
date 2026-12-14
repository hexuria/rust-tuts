use basics_05_ownership::exercises::*;
use std::cell::RefCell;

#[test]
fn ex1_len_message() {
    assert_eq!(len_message("ferris"), "ferris has 6 bytes");
    assert_eq!(len_message(""), " has 0 bytes");
    // len() counts bytes, not characters: 'é' is two bytes in UTF-8.
    assert_eq!(len_message("héllo"), "héllo has 6 bytes");
    let owned = String::from("crab");
    assert_eq!(len_message(&owned), "crab has 4 bytes");
    assert_eq!(owned, "crab"); // still ours
}

#[test]
fn ex1_both_messages() {
    let (a, b) = both_messages(String::from("ferris"));
    assert_eq!(a, "ferris has 6 bytes");
    assert_eq!(b, a);
}

// Exercise 2: the program from the lesson, with `println!` replaced by a log
// so the test can compare it with the prediction.
thread_local! {
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn log(line: String) {
    LOG.with(|l| l.borrow_mut().push(line));
}

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        log(format!("drop {}", self.0));
    }
}

fn eat(n: Noisy) {
    log(format!("eating {}", n.0));
}

fn program() {
    let x = Noisy("x");
    let y = Noisy("y");
    eat(x);
    let _z = Noisy("z");
    let _ = y;
    log("end".to_string());
}

#[test]
fn ex2_prediction_matches_the_real_output() {
    LOG.with(|l| l.borrow_mut().clear());
    program();
    let actual = LOG.with(|l| l.borrow().clone());
    assert_eq!(predicted_drop_output(), actual);
}

#[test]
fn ex3_latest() {
    let empty = Inbox { messages: vec![] };
    assert_eq!(empty.latest(), None);
    let inbox = Inbox {
        messages: vec!["hi".into(), "lunch?".into()],
    };
    assert_eq!(inbox.latest().map(String::as_str), Some("lunch?"));
    assert_eq!(inbox.messages.len(), 2); // latest only borrows
}

#[test]
fn ex3_drain_all_returns_everything_in_order() {
    let mut inbox = Inbox {
        messages: vec!["a".into(), "b".into(), "c".into()],
    };
    let taken = inbox.drain_all();
    assert_eq!(taken, vec!["a", "b", "c"]);
    assert!(inbox.messages.is_empty());
    assert_eq!(inbox.latest(), None);
}

#[test]
fn ex3_inbox_is_usable_after_drain() {
    let mut inbox = Inbox {
        messages: vec!["old".into()],
    };
    let _ = inbox.drain_all();
    inbox.messages.push("new".into());
    assert_eq!(inbox.latest().map(String::as_str), Some("new"));
    assert_eq!(inbox.drain_all(), vec!["new"]);
    assert_eq!(inbox.drain_all(), Vec::<String>::new());
}

#[test]
fn ex4_rename() {
    let mut u = User { name: "old".into() };
    let old = rename(&mut u, "new".into());
    assert_eq!(old, "old");
    assert_eq!(u.name, "new");
    let older = rename(&mut u, String::new());
    assert_eq!(older, "new");
    assert_eq!(u.name, "");
}
