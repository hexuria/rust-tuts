// Lesson section 3: Transitioning through &mut self
// Quiz: Copy states can be matched by value behind &mut.

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase { Init, Running, Done }

struct Job { phase: Phase }

impl Job {
    fn tick(&mut self) {
        self.phase = match self.phase {
            Phase::Init => Phase::Running,
            Phase::Running => Phase::Done,
            Phase::Done => Phase::Done,
        };
    }
}

fn main() {
    let mut j = Job { phase: Phase::Init };
    j.tick();
    j.tick();
    j.tick();
    println!("{:?}", j.phase);
}

// expect-stdout:
// Done
