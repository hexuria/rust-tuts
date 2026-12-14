// Lesson section 3: Transitioning through &mut self
// Quiz: mem::take needs T: Default.
// expect-error: E0277

enum Conn { Idle, Connected { session: String }, Closed }

struct Machine { state: Conn }

impl Machine {
    fn close(&mut self) {
        self.state = match std::mem::take(&mut self.state) {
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
