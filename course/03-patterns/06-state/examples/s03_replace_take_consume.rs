// Lesson section 3: Transitioning through &mut self
// The fixes: mem::replace, mem::take, in-place edits, consuming self.

#![allow(dead_code)] // `reason` is only read through Debug
use std::mem;

#[derive(Debug, Default)]
enum Conn {
    #[default]
    Idle,
    Connecting { attempts: u32 },
    Connected { session: String },
    Closed { reason: String },
}

struct Machine {
    state: Conn,
    log: Vec<String>,
}

impl Machine {
    // Fix 1: mem::replace with an explicit placeholder
    fn connect(&mut self) {
        self.state = match mem::replace(&mut self.state, Conn::Idle) {
            Conn::Idle => Conn::Connecting { attempts: 1 },
            Conn::Connecting { attempts } => Conn::Connecting { attempts: attempts + 1 },
            other => other,
        };
    }

    // Fix 2: mem::take puts Default::default() in the slot
    fn established(&mut self, id: &str) {
        self.state = match mem::take(&mut self.state) {
            Conn::Connecting { attempts } => {
                self.log.push(format!("connected after {attempts} attempts"));
                Conn::Connected { session: id.to_string() }
            }
            other => other,
        };
    }

    // No move needed when the variant stays the same: edit in place
    fn rename(&mut self, id: &str) {
        if let Conn::Connected { session } = &mut self.state {
            session.clear();
            session.push_str(id);
        }
    }

    // Fix 3: consume the owner and return it; moving out of an owned value is fine
    fn close(mut self, reason: &str) -> Machine {
        if let Conn::Connected { session } = self.state {
            self.log.push(format!("closing {session}"));
        }
        self.state = Conn::Closed { reason: reason.to_string() };
        self
    }
}

fn main() {
    let mut m = Machine { state: Conn::Idle, log: Vec::new() };
    m.connect();
    m.connect();
    m.established("s-1");
    m.rename("s-2");
    let m = m.close("bye");
    println!("{:?}", m.state);
    println!("{:?}", m.log);
}

// expect-stdout:
// Closed { reason: "bye" }
// ["connected after 2 attempts", "closing s-2"]
