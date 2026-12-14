// Lesson section 5: The never type `!` and diverging functions

fn fail(msg: &str) -> ! {
    panic!("fatal: {msg}")
}

#[allow(dead_code)] // never called here: it would run forever
fn serve() -> ! {
    loop {
        // accept connections forever; no `break`, so the loop has type !
    }
}

fn port(s: &str) -> u16 {
    match s.parse() {
        Ok(p) => p,                                     // u16
        Err(e) => fail(&format!("bad port {s:?}: {e}")), // ! coerces to u16
    }
}

fn parse_or_quit(s: &str) -> u32 {
    let n: u32 = match s.parse() {
        Ok(n) => n,
        Err(_) => std::process::exit(2),         // exit returns !
    };
    n * 2
}

// A body of type ! satisfies any return type.
#[allow(dead_code)]
fn forever() -> i32 { loop {} }

fn main() {
    println!("{}", port("8080"));          // 8080
    println!("{}", parse_or_quit("21"));   // 42

    // continue is also an expression of type !
    let mut sum = 0;
    for x in [Some(1), None, Some(3)] {
        let v = match x { Some(v) => v, None => continue };
        sum += v;
    }
    println!("{sum}");                     // 4
}

// expect-stdout:
// 8080
// 42
// 4
