// Lesson section 1: RAII in Rust: the resource lives exactly as long as the value

struct Conn {
    name: &'static str,
}

impl Conn {
    fn open(name: &'static str) -> Conn {
        println!("open {name}");
        Conn { name }
    }
}

impl Drop for Conn {
    fn drop(&mut self) {
        println!("close {}", self.name);
    }
}

fn parse(input: &str) -> Result<i32, std::num::ParseIntError> {
    let _db = Conn::open("db");
    let n: i32 = input.trim().parse()?; // early exit through ?
    if n < 0 {
        return Ok(0); // early exit through return
    }
    let _cache = Conn::open("cache");
    Ok(n * 2)
}

fn main() {
    println!("{:?}", parse("21"));
    println!("{:?}", parse("x"));
    println!("{:?}", parse("-5"));
}

// expect-stdout:
// open db
// open cache
// close cache
// close db
// Ok(42)
// open db
// close db
// Err(ParseIntError { kind: InvalidDigit })
// open db
// close db
// Ok(0)
