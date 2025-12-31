// Sample Rust project for testing

pub mod config;
pub mod database;
pub mod models;

use config::Config;
use database::Database;
use models::User;

/// Main processor struct
pub struct Processor {
    config: Config,
    db: Database,
}

impl Processor {
    /// Create new processor
    pub fn new(config: Config, db: Database) -> Self {
        Self { config, db }
    }

    /// Process user data
    pub fn process_user(&self, user: &User) -> Result<(), String> {
        if !self.validate_user(user) {
            return Err("Invalid user".to_string());
        }

        self.db.save_user(user)?;
        Ok(())
    }

    /// Validate user data
    fn validate_user(&self, user: &User) -> bool {
        !user.name.is_empty() && user.id > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_user() {
        let config = Config::default();
        let db = Database::new_in_memory();
        let processor = Processor::new(config, db);

        let user = User {
            id: 1,
            name: "Test User".to_string(),
            email: "test@example.com".to_string(),
        };

        assert!(processor.process_user(&user).is_ok());
    }
}
