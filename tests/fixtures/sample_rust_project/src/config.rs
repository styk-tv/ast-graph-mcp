/// Configuration struct
#[derive(Debug, Clone)]
pub struct Config {
    pub timeout: u64,
    pub max_connections: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            timeout: 30,
            max_connections: 10,
        }
    }
}

impl Config {
    pub fn new(timeout: u64, max_connections: usize) -> Self {
        Self {
            timeout,
            max_connections,
        }
    }

    pub fn get_timeout(&self) -> u64 {
        self.timeout
    }
}
