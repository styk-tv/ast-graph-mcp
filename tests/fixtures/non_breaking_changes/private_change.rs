// Non-breaking change: Private function modification

pub fn public_api() -> String {
    internal_helper()
}

// BEFORE:
/*
fn internal_helper() -> String {
    "old implementation".to_string()
}
*/

// AFTER (NON-BREAKING - private function):
fn internal_helper() -> String {
    // Changed implementation but private, so non-breaking
    format!("new implementation at {}", std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs())
}
