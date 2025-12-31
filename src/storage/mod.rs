// Storage module using Sled

use crate::error::Result;
use sled::Db;
use std::path::Path;

/// Database wrapper for persistent storage
pub struct Database {
    db: Db,
}

impl Database {
    /// Create or open database at path
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        let db = sled::open(path)?;
        Ok(Self { db })
    }

    /// Store a key-value pair
    pub fn insert(&self, key: &[u8], value: &[u8]) -> Result<()> {
        self.db.insert(key, value)?;
        Ok(())
    }

    /// Retrieve a value by key
    pub fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>> {
        let result = self.db.get(key)?.map(|ivec| ivec.to_vec());
        Ok(result)
    }

    /// Delete a key
    pub fn remove(&self, key: &[u8]) -> Result<()> {
        self.db.remove(key)?;
        Ok(())
    }

    /// Health check
    pub fn health_check(&self) -> Result<()> {
        self.db.flush()?;
        Ok(())
    }
}
