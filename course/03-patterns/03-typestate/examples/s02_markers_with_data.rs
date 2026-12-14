// Lesson section 2: Separate types per state vs one generic type with markers

struct Disconnected;
struct Connected { session: u64 }

struct Client<S> {
    host: String,
    state: S,
}

impl Client<Disconnected> {
    fn new(host: &str) -> Self { Client { host: host.into(), state: Disconnected } }
    fn connect(self, session: u64) -> Client<Connected> {
        Client { host: self.host, state: Connected { session } }
    }
}

impl Client<Connected> {
    fn session(&self) -> u64 { self.state.session }
}

fn main() {
    let c = Client::new("example.org").connect(42);
    println!("{} session {}", c.host, c.session()); // example.org session 42
}

// expect-stdout:
// example.org session 42
