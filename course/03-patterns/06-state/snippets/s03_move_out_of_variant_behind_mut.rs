// Lesson section 3: Transitioning through &mut self
// Matching self.state by value behind &mut self is E0507.
// expect-error: E0507

enum Conn {
    Idle,
    Connected { session: String },
    Closed,
}

struct Machine { state: Conn }

impl Machine {
    fn close(&mut self) {
        self.state = match self.state {
            Conn::Connected { session } => {
                println!("closing {session}");
                Conn::Closed
            }
            other => other,
        };
    }
}

fn main() {
    let mut m = Machine { state: Conn::Idle };
    m.close();
}
