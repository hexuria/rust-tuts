// Lesson section 10: Recap cheat sheet
// Quiz: the statement form of mem::replace can leave the placeholder behind.

#[derive(Debug)]
enum Upload {
    Idle,
    Sending { sent: u32 },
    Done,
    Poisoned,
}

impl Upload {
    fn chunk(&mut self, n: u32) {
        match std::mem::replace(self, Upload::Poisoned) {
            Upload::Idle => *self = Upload::Sending { sent: n },
            Upload::Sending { sent } if sent + n >= 10 => *self = Upload::Done,
            Upload::Sending { sent } => *self = Upload::Sending { sent: sent + n },
            Upload::Done => return,
            Upload::Poisoned => unreachable!(),
        }
    }
}

fn main() {
    let mut u = Upload::Idle;
    for n in [4, 4, 4, 4] {
        u.chunk(n);
    }
    println!("{u:?}");
}

// expect-stdout:
// Poisoned
