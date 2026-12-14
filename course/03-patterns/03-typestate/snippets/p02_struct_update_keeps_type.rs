// Primer: Before the exercises
// expect-error: E0308

struct Missing;
struct Set<T>(T);

struct Builder<H, P> {
    host: H,
    port: P,
    workers: usize,
}

impl<P> Builder<Missing, P> {
    fn host(self, h: &str) -> Builder<Set<String>, P> {
        Builder { host: Set(h.to_string()), ..self }
    }
}

fn main() {
    let b = Builder { host: Missing, port: Missing, workers: 4 }.host("localhost");
    println!("{}", b.workers);
}
