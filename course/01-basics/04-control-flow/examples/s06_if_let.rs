// Lesson section 6: if let

#[allow(dead_code)]
enum Cmd { Move { dx: i32, dy: i32 }, Say(String), Quit }   // the enum from section 7

fn main() {
    let cfg: Option<u16> = Some(8080);
    if let Some(port) = cfg {
        println!("port {port}");     // port is only in scope here
    } else {
        println!("default");
    }

    let c = Cmd::Say("hi".into());
    if let Cmd::Say(msg) = &c {     // match on a reference: msg is &String, c isn't moved
        println!("says {msg}");
    }
}

// expect-stdout:
// port 8080
// says hi
