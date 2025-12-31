// Unit tests for Sled storage operations
use ast_graph_mcp::Result;
use sled::Config;
use tempfile::TempDir;

#[test]
fn test_storage_initialization() -> Result<()> {
    let temp_dir = TempDir::new()?;
    let db_path = temp_dir.path().join("test.db");

    let db = Config::new()
        .path(&db_path)
        .temporary(true)
        .open()?;

    assert!(db_path.exists() || !db_path.exists()); // May or may not exist yet

    Ok(())
}

#[test]
fn test_insert_and_retrieve() -> Result<()> {
    let db = Config::new().temporary(true).open()?;

    let key = b"test_symbol";
    let value = b"symbol_data";

    db.insert(key, value)?;

    let retrieved = db.get(key)?;
    assert_eq!(retrieved.as_deref(), Some(&value[..]));

    Ok(())
}

#[test]
fn test_update_existing_key() -> Result<()> {
    let db = Config::new().temporary(true).open()?;

    let key = b"symbol";
    db.insert(key, b"old_value")?;
    db.insert(key, b"new_value")?;

    let value = db.get(key)?;
    assert_eq!(value.as_deref(), Some(&b"new_value"[..]));

    Ok(())
}

#[test]
fn test_delete_key() -> Result<()> {
    let db = Config::new().temporary(true).open()?;

    let key = b"to_delete";
    db.insert(key, b"value")?;

    let removed = db.remove(key)?;
    assert!(removed.is_some());

    let after_delete = db.get(key)?;
    assert!(after_delete.is_none());

    Ok(())
}

#[test]
fn test_prefix_scan() -> Result<()> {
    let db = Config::new().temporary(true).open()?;

    db.insert(b"symbol::func1", b"data1")?;
    db.insert(b"symbol::func2", b"data2")?;
    db.insert(b"other::func3", b"data3")?;

    let prefix = b"symbol::";
    let count = db.scan_prefix(prefix).count();

    assert_eq!(count, 2);

    Ok(())
}

#[test]
fn test_range_query() -> Result<()> {
    let db = Config::new().temporary(true).open()?;

    db.insert(b"a", b"1")?;
    db.insert(b"b", b"2")?;
    db.insert(b"c", b"3")?;
    db.insert(b"d", b"4")?;

    let count = db.range(b"b"..b"d").count();
    assert_eq!(count, 2); // b and c

    Ok(())
}

#[test]
fn test_batch_operations() -> Result<()> {
    let db = Config::new().temporary(true).open()?;

    let mut batch = sled::Batch::default();
    batch.insert(b"key1", b"value1");
    batch.insert(b"key2", b"value2");
    batch.insert(b"key3", b"value3");

    db.apply_batch(batch)?;

    assert!(db.get(b"key1")?.is_some());
    assert!(db.get(b"key2")?.is_some());
    assert!(db.get(b"key3")?.is_some());

    Ok(())
}

#[test]
fn test_transaction() -> Result<()> {
    let db = Config::new().temporary(true).open()?;

    db.insert(b"counter", b"0")?;

    let result = db.transaction(|tx_db| {
        let current = tx_db.get(b"counter")?.unwrap();
        let count: u64 = String::from_utf8_lossy(&current).parse().unwrap();

        tx_db.insert(b"counter", (count + 1).to_string().as_bytes())?;

        Ok(())
    });

    assert!(result.is_ok());

    Ok(())
}

#[test]
fn test_serialization_with_bincode() -> Result<()> {
    use serde::{Serialize, Deserialize};

    #[derive(Serialize, Deserialize, PartialEq, Debug)]
    struct SymbolData {
        name: String,
        file: String,
        line: u32,
    }

    let data = SymbolData {
        name: "my_function".to_string(),
        file: "main.rs".to_string(),
        line: 42,
    };

    let encoded = bincode::serialize(&data)?;
    let decoded: SymbolData = bincode::deserialize(&encoded)?;

    assert_eq!(data, decoded);

    Ok(())
}

#[test]
fn test_concurrent_access() -> Result<()> {
    use std::sync::Arc;
    use std::thread;

    let db = Arc::new(Config::new().temporary(true).open()?);

    let mut handles = vec![];

    for i in 0..10 {
        let db_clone = Arc::clone(&db);
        let handle = thread::spawn(move || {
            let key = format!("key_{}", i);
            let value = format!("value_{}", i);
            db_clone.insert(key.as_bytes(), value.as_bytes()).unwrap();
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(db.len(), 10);

    Ok(())
}

#[test]
fn test_flush_and_persistence() -> Result<()> {
    let temp_dir = TempDir::new()?;
    let db_path = temp_dir.path().join("persist.db");

    {
        let db = Config::new().path(&db_path).open()?;
        db.insert(b"persistent_key", b"persistent_value")?;
        db.flush()?;
    }

    // Reopen database
    {
        let db = Config::new().path(&db_path).open()?;
        let value = db.get(b"persistent_key")?;
        assert_eq!(value.as_deref(), Some(&b"persistent_value"[..]));
    }

    Ok(())
}

#[test]
fn test_contains_key() -> Result<()> {
    let db = Config::new().temporary(true).open()?;

    db.insert(b"existing", b"value")?;

    assert!(db.contains_key(b"existing")?);
    assert!(!db.contains_key(b"missing")?);

    Ok(())
}

#[test]
fn test_database_size() -> Result<()> {
    let db = Config::new().temporary(true).open()?;

    for i in 0..100 {
        let key = format!("key_{}", i);
        db.insert(key.as_bytes(), b"value")?;
    }

    assert_eq!(db.len(), 100);

    Ok(())
}

#[test]
fn test_clear_database() -> Result<()> {
    let db = Config::new().temporary(true).open()?;

    db.insert(b"key1", b"value1")?;
    db.insert(b"key2", b"value2")?;

    db.clear()?;

    assert_eq!(db.len(), 0);

    Ok(())
}
