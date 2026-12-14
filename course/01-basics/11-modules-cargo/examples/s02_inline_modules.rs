// Lesson section 2: The module tree and the file layout

mod garden {
    pub mod vegetables {
        pub struct Carrot {
            pub length_cm: u32,
        }

        pub fn harvest() -> Carrot {
            Carrot { length_cm: 18 }
        }
    }

    pub mod tools {
        pub fn sharpen() -> &'static str {
            "sharp"
        }
    }
}

fn main() {
    let c = garden::vegetables::harvest();
    println!("carrot, {} cm", c.length_cm);    // carrot, 18 cm
    println!("{}", garden::tools::sharpen());  // sharp
}

// expect-stdout:
// carrot, 18 cm
// sharp
