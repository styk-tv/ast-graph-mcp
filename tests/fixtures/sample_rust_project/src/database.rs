use crate::models::User;
use std::collections::HashMap;

/// Database connection
pub struct Database {
    users: HashMap<u64, User>,
}

impl Database {
    pub fn new_in_memory() -> Self {
        Self {
            users: HashMap::new(),
        }
    }

    pub fn save_user(&mut self, user: &User) -> Result<(), String> {
        self.users.insert(user.id, user.clone());
        Ok(())
    }

    pub fn find_user(&self, id: u64) -> Option<&User> {
        self.users.get(&id)
    }

    pub fn delete_user(&mut self, id: u64) -> bool {
        self.users.remove(&id).is_some()
    }
}
