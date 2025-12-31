// Non-breaking change: Function implementation change

// BEFORE:
/*
pub fn calculate(x: i32, y: i32) -> i32 {
    x + y
}
*/

// AFTER (NON-BREAKING - same signature):
pub fn calculate(x: i32, y: i32) -> i32 {
    // Implementation changed but signature unchanged
    x.saturating_add(y) // Better overflow handling
}
