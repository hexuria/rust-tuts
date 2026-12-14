// Lesson section 7: Data layout and cache locality

#[allow(dead_code)]
struct Particle {
    pos: [f32; 3],
    vel: [f32; 3],
    mass: f32,
    alive: bool,
}

const LINE: usize = 64; // cache line size on x86_64
const N: usize = 1_000_000;

fn main() {
    let aos_lines = N * size_of::<Particle>() / LINE;
    let mass_lines = N * size_of::<f32>() / LINE;
    let alive_lines = N * size_of::<bool>() / LINE;
    println!("AoS:  {aos_lines}");
    println!("SoA:  {} ({mass_lines} + {alive_lines})", mass_lines + alive_lines);
}

// expect-stdout:
// AoS:  500000
// SoA:  78125 (62500 + 15625)
