// Breaking change: Trait method removal

// BEFORE:
/*
pub trait Processor {
    fn process(&self, data: &[u8]) -> Vec<u8>;
    fn validate(&self) -> bool;
    fn reset(&mut self);
}
*/

// AFTER (BREAKING):
pub trait Processor {
    fn process(&self, data: &[u8]) -> Vec<u8>;
    // Method 'validate' removed - BREAKING!
    // Method 'reset' removed - BREAKING!
}
