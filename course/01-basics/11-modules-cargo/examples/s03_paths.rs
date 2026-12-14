// Lesson section 3: Paths: crate, self and super

mod kitchen {
    pub fn sink() -> &'static str {
        "sink"
    }

    pub mod oven {
        pub fn bake() -> String {
            let t = self::temperature(); // relative: this module (oven)
            let s = super::sink();       // relative: the parent (kitchen)
            let l = crate::lights();     // absolute: from the crate root
            format!("bake at {t}, next to the {s}, {l}")
        }

        fn temperature() -> u32 {
            200
        }
    }
}

fn lights() -> &'static str {
    "lights on"
}

fn main() {
    println!("{}", kitchen::oven::bake());   // relative to the crate root
    println!("{}", crate::kitchen::sink());  // absolute
}

// expect-stdout:
// bake at 200, next to the sink, lights on
// sink
