// Lesson section 3 quiz: implementing your own trait for Vec<u8> is allowed

trait Checksum {
    fn checksum(&self) -> u32;
}

impl Checksum for Vec<u8> {
    fn checksum(&self) -> u32 {
        self.iter().map(|&b| b as u32).sum()
    }
}

fn main() {
    println!("{}", vec![1u8, 2, 250].checksum());   // 253
}

// expect-stdout:
// 253
