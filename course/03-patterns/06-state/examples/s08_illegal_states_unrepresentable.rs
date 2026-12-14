// Lesson section 8: Testing and debugging state machines
// Flags vs an enum that carries exactly the valid data.

struct Socket;

// Before: 2 x 2 x 2 combinations of the "state" fields, most of them nonsense.
// connected == true with socket == None? last_error while connected?
struct ConnFlags {
    connected: bool,
    socket: Option<Socket>,
    last_error: Option<String>,
    retries: u32,
}

// After: each variant carries exactly what is valid in it.
enum ConnState {
    Disconnected { retries: u32, last_error: Option<String> },
    Connected { socket: Socket },
}

impl ConnState {
    fn socket(&self) -> Option<&Socket> {
        match self {
            ConnState::Connected { socket } => Some(socket),
            ConnState::Disconnected { .. } => None,
        }
    }
}

fn main() {}
