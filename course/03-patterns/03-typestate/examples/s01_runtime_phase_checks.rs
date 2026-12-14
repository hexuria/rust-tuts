// Lesson section 1: The idea: the state is the type

#[derive(PartialEq, Debug)]
enum Phase { Start, Headers, Body }

struct Response { phase: Phase, out: String }

impl Response {
    fn new() -> Self { Response { phase: Phase::Start, out: String::new() } }

    fn status(&mut self, code: u16) -> Result<(), String> {
        if self.phase != Phase::Start {
            return Err(format!("status in phase {:?}", self.phase));
        }
        self.out.push_str(&format!("HTTP/1.1 {code}\r\n"));
        self.phase = Phase::Headers;
        Ok(())
    }

    fn header(&mut self, k: &str, v: &str) -> Result<(), String> {
        if self.phase != Phase::Headers {
            return Err(format!("header in phase {:?}", self.phase));
        }
        self.out.push_str(&format!("{k}: {v}\r\n"));
        Ok(())
    }

    fn body(&mut self, b: &str) -> Result<(), String> {
        if self.phase != Phase::Headers {
            return Err(format!("body in phase {:?}", self.phase));
        }
        self.out.push_str("\r\n");
        self.out.push_str(b);
        self.phase = Phase::Body;
        Ok(())
    }
}

fn main() {
    let mut r = Response::new();
    r.status(200).unwrap();
    r.body("hi").unwrap();
    println!("{:?}", r.header("X-Late", "1")); // Err("header in phase Body")
}

// expect-stdout:
// Err("header in phase Body")
