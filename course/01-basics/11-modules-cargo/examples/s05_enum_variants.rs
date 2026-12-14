// Lesson section 5: Structs, enums and privacy (enum variants and their fields are public)

mod accounts {
    #[derive(Debug)]
    pub enum Status {
        Active,
        Suspended { reason: String, days: u32 },
    }
}

use accounts::Status;

fn main() {
    let s = Status::Suspended { reason: "spam".to_string(), days: 3 };
    match &s {
        Status::Active => println!("active"),
        Status::Suspended { reason, days } => println!("suspended {days} days: {reason}"),
    }
    println!("{:?}", Status::Active);
}

// expect-stdout:
// suspended 3 days: spam
// Active
