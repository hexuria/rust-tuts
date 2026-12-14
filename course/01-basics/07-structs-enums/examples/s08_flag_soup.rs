// Lesson section 8: the "before" version, a struct of flags and optionals
// It compiles, which is the problem: nothing stops illegal combinations.

#[allow(dead_code)]
// Before: many representable-but-illegal states
struct Conn {
    connecting: bool,
    connected: bool,           // both true? neither?
    session_id: Option<u64>,   // Some while disconnected?
    error: Option<String>,     // error AND session id?
}

fn main() {
    let nonsense = Conn { connecting: true, connected: true, session_id: None, error: Some("?".into()) };
    let _ = nonsense;
}
