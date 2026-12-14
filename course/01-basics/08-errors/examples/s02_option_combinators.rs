// Lesson section 2: the Option<T> API

fn find_user(id: u32) -> Option<&'static str> {
    match id { 1 => Some("ada"), 2 => Some("grace"), _ => None }
}

fn main() {
    let port: Option<&str> = Some("8080");

    // map: transform the Some value, leave None alone
    let len = port.map(|p| p.len());                         // Some(4)

    // and_then: the closure itself returns an Option (flat-map)
    let n: Option<u16> = port.and_then(|p| p.parse().ok());    // Some(8080)
    let bad: Option<u16> = Some("http").and_then(|p| p.parse().ok()); // None

    // unwrap_or: eager default; unwrap_or_else: lazy default
    let a = None.unwrap_or(3000u16);                          // 3000
    let b = None.unwrap_or_else(|| 40 + 2);                    // 42

    // filter: keep Some only if the predicate holds (gets &T)
    let even = Some(4).filter(|x| x % 2 == 0);                  // Some(4)
    let odd  = Some(3).filter(|x| x % 2 == 0);                  // None

    // ok_or / ok_or_else: Option -> Result, supplying the error
    let e: Result<&str, String> = find_user(9).ok_or(format!("no user {}", 9));
    // Err("no user 9")

    // take: move the value out, leaving None behind (needs &mut self)
    let mut slot = Some(5);
    let got = slot.take();                                   // got = Some(5), slot = None

    println!("{len:?} {n:?} {bad:?} {a} {b} {even:?} {odd:?}");
    println!("{e:?} {got:?} {slot:?}");
}

// expect-stdout:
// Some(4) Some(8080) None 3000 42 Some(4) None
// Err("no user 9") Some(5) None
