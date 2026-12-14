// Primer: Before the exercises
// expect-error: E0502
struct Inbox {
    messages: Vec<String>,
}

impl Inbox {
    fn latest(&self) -> Option<&String> {      // the result borrows from self
        self.messages.last()
    }
}

fn main() {
    let mut inbox = Inbox { messages: vec!["hi".to_string()] };
    let last = inbox.latest();
    inbox.messages.push("more".to_string());   // error[E0502]: cannot borrow `inbox.messages` as mutable
    println!("{last:?}");
}
