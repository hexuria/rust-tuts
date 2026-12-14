// Lesson section 7: Operator and conversion traits

#[derive(Debug)]
struct Even(u32);

impl TryFrom<u32> for Even {
    type Error = String;
    fn try_from(v: u32) -> Result<Self, Self::Error> {
        if v % 2 == 0 { Ok(Even(v)) } else { Err(format!("{v} is odd")) }
    }
}

struct Email(String);

impl From<&str> for Email {
    fn from(s: &str) -> Self {
        Email(s.to_lowercase())
    }
}

fn send(to: impl Into<Email>) -> String {
    let e: Email = to.into();
    e.0
}

fn main() {
    let ok: Result<Even, _> = 4u32.try_into();
    let bad = Even::try_from(7);
    println!("{:?} {:?}", ok.map(|e| e.0), bad); // Ok(4) Err("7 is odd")
    println!("{}", send("Bob@Example.com")); // bob@example.com
}

// expect-stdout:
// Ok(4) Err("7 is odd")
// bob@example.com
