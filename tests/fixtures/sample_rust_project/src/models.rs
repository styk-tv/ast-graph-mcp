use serde::{Deserialize, Serialize};

/// User model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
}

impl User {
    pub fn new(id: u64, name: String, email: String) -> Self {
        Self { id, name, email }
    }

    pub fn is_valid(&self) -> bool {
        !self.name.is_empty() && !self.email.is_empty()
    }
}

/// Post model
#[derive(Debug, Clone)]
pub struct Post {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    pub content: String,
}

impl Post {
    pub fn new(id: u64, user_id: u64, title: String, content: String) -> Self {
        Self {
            id,
            user_id,
            title,
            content,
        }
    }
}
