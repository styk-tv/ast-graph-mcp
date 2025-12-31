// Breaking change: Function signature modification

// BEFORE:
/*
pub fn process_data(input: &str) -> Result<String, Error> {
    Ok(input.to_uppercase())
}
*/

// AFTER (BREAKING):
pub fn process_data(input: &str, options: ProcessOptions) -> Result<String, Error> {
    if options.uppercase {
        Ok(input.to_uppercase())
    } else {
        Ok(input.to_string())
    }
}

pub struct ProcessOptions {
    pub uppercase: bool,
}

#[derive(Debug)]
pub struct Error;
