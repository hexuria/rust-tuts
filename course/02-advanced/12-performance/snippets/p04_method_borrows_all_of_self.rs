// Primer: Before the exercises
// expect-error: E0502

struct Columns {
    pos: Vec<f32>,
    vel: Vec<f32>,
}

impl Columns {
    fn pos_mut(&mut self) -> &mut Vec<f32> {
        &mut self.pos
    }
}

fn main() {
    let mut c = Columns { pos: vec![0.0, 10.0], vel: vec![1.0, -2.0] };
    // The signature says "borrows all of c", so c.vel is locked too.
    for (p, v) in c.pos_mut().iter_mut().zip(&c.vel) {
        *p += v * 0.5;
    }
    println!("{:?}", c.pos);
}
