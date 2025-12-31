// Breaking change: Public struct field removal

// BEFORE:
/*
pub struct Config {
    pub timeout: u64,
    pub retries: u32,
    pub endpoint: String,
}
*/

// AFTER (BREAKING):
pub struct Config {
    pub timeout: u64,
    // Field 'retries' removed - BREAKING!
    pub endpoint: String,
}
