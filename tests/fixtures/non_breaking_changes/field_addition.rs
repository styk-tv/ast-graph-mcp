// Non-breaking change: Struct field addition with Default

// BEFORE:
/*
pub struct Config {
    pub timeout: u64,
}
*/

// AFTER (NON-BREAKING with Default):
#[derive(Default)]
pub struct Config {
    pub timeout: u64,
    #[default = 3]
    pub retries: u32, // New field with default
}
