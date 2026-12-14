// Lesson section 4: Event-driven machines
// Quiz: try_fold stops at the first rejected event.

#[derive(Debug, Clone, Copy, PartialEq)]
enum Door { Open, Closed, Locked }

#[derive(Debug, Clone, Copy)]
enum Ev { Open, Close, Lock, Unlock }

fn next(d: Door, e: Ev) -> Result<Door, (Door, Ev)> {
    match (d, e) {
        (Door::Closed, Ev::Open) => Ok(Door::Open),
        (Door::Open, Ev::Close) => Ok(Door::Closed),
        (Door::Closed, Ev::Lock) => Ok(Door::Locked),
        (Door::Locked, Ev::Unlock) => Ok(Door::Closed),
        (d, e) => Err((d, e)),
    }
}

fn main() {
    let script = [Ev::Close, Ev::Lock, Ev::Open, Ev::Unlock];
    let r = script.into_iter().try_fold(Door::Open, next);
    println!("{r:?}");
}

// expect-stdout:
// Err((Locked, Open))
