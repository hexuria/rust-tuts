// Lesson section 5: The alternative: config structs with `Default`

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub workers: usize,
    pub tls: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        ServerConfig { host: "127.0.0.1".into(), port: 8080, workers: 4, tls: false }
    }
}

fn main() {
    let dev = ServerConfig::default();
    let prod = ServerConfig { host: "0.0.0.0".into(), workers: 16, tls: true, ..Default::default() };
    let staging = ServerConfig { port: 9090, ..prod.clone() };

    // Conditional configuration is ordinary field assignment.
    let mut local = ServerConfig::default();
    if std::env::var_os("SOME_UNSET_VARIABLE_FOR_THIS_DEMO").is_some() {
        local.workers = 1;
    }

    println!("{dev:?}");
    println!("{prod:?}");
    println!("{}:{} tls={}", staging.host, staging.port, staging.tls);
    println!("{}", local.workers);
}

// expect-stdout:
// ServerConfig { host: "127.0.0.1", port: 8080, workers: 4, tls: false }
// ServerConfig { host: "0.0.0.0", port: 8080, workers: 16, tls: true }
// 0.0.0.0:9090 tls=true
// 4
