// Primer: Before the exercises

struct Columns {
    pos: Vec<f32>,
    vel: Vec<f32>,
}

fn main() {
    let mut c = Columns { pos: vec![0.0, 10.0], vel: vec![1.0, -2.0] };

    // One field borrowed mutably, another shared: the borrow checker sees two places.
    for (p, v) in c.pos.iter_mut().zip(&c.vel) {
        *p += v * 0.5;
    }
    println!("{:?}", c.pos); // [0.5, 9.0]

    // zip of zip gives nested tuples, and the pattern mirrors them.
    let total: f32 = c.pos.iter()
        .zip(&c.vel)
        .zip([true, false])
        .filter(|&(_, alive)| alive)
        .map(|((p, _v), _alive)| p)
        .sum();
    println!("{total}"); // 0.5
}

// expect-stdout:
// [0.5, 9.0]
// 0.5
