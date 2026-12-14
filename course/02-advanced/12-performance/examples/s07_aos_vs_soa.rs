// Lesson section 7: Data layout and cache locality

#[derive(Clone, Copy)]
struct Particle {
    pos: [f32; 3],
    vel: [f32; 3],
    mass: f32,
    alive: bool,
}

// Array of structs: the loop wants 5 bytes per particle but pulls in all 32.
fn alive_mass_aos(ps: &[Particle]) -> f32 {
    ps.iter().filter(|p| p.alive).map(|p| p.mass).sum()
}

// Struct of arrays: the loop streams through two dense columns.
struct Particles {
    pos: Vec<[f32; 3]>,
    vel: Vec<[f32; 3]>,
    mass: Vec<f32>,
    alive: Vec<bool>,
}

fn alive_mass_soa(ps: &Particles) -> f32 {
    ps.mass.iter().zip(&ps.alive).filter(|&(_, &a)| a).map(|(&m, _)| m).sum()
}

fn main() {
    let aos: Vec<Particle> = (0..1000)
        .map(|i| Particle { pos: [0.0; 3], vel: [1.0; 3], mass: 2.0, alive: i % 4 != 0 })
        .collect();
    let soa = Particles {
        pos: aos.iter().map(|p| p.pos).collect(),
        vel: aos.iter().map(|p| p.vel).collect(),
        mass: aos.iter().map(|p| p.mass).collect(),
        alive: aos.iter().map(|p| p.alive).collect(),
    };
    println!("Particle is {} bytes", size_of::<Particle>());
    println!("{} {}", alive_mass_aos(&aos), alive_mass_soa(&soa));
    println!("{} {}", soa.pos.len(), soa.vel.len());
}

// expect-stdout:
// Particle is 32 bytes
// 1500 1500
// 1000 1000
