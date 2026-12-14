// Primer: Before the exercises
#[derive(Debug, Clone, Copy)]
enum Ev {
    Up,
    Down,
}

#[derive(Debug)]
struct Floor(u8);

impl Floor {
    fn next(self, ev: Ev) -> Result<Floor, String> {
        match (self.0, ev) {
            (3, Ev::Up) => Err("already at the top".to_string()),
            (0, Ev::Down) => Err("already at the bottom".to_string()),
            (n, Ev::Up) => Ok(Floor(n + 1)),
            (n, Ev::Down) => Ok(Floor(n - 1)),
        }
    }
}

fn main() {
    let script = [Ev::Up, Ev::Up, Ev::Down];
    // The path `Floor::next` is a value that implements FnMut(Floor, Ev) -> Result<..>
    let r = script.iter().copied().try_fold(Floor(0), Floor::next);
    println!("{r:?}"); // Ok(Floor(1))
    // The same call with the closure written out
    let r = script.iter().copied().try_fold(Floor(0), |f, e| f.next(e));
    println!("{r:?}"); // Ok(Floor(1))
    // try_fold stops at the first Err: the last two events are never applied
    let r = [Ev::Down, Ev::Up, Ev::Up].into_iter().try_fold(Floor(0), Floor::next);
    println!("{r:?}"); // Err("already at the bottom")
    // A function item is a zero-sized value
    println!("{}", std::mem::size_of_val(&Floor::next)); // 0
}

// expect-stdout:
// Ok(Floor(1))
// Ok(Floor(1))
// Err("already at the bottom")
// 0
