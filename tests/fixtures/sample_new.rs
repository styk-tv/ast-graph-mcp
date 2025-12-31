// Sample new version with breaking changes

pub fn process_order(id: u64, user_id: u64) -> Result<bool, String> {
    println!("Processing order {} for user {}", id, user_id);
    Ok(true)
}

pub struct Order {
    pub id: u64,
    pub amount: f64,
    pub status: OrderStatus,
}

pub enum OrderStatus {
    Pending,
    Processing,
    Completed,
    Cancelled,
    Failed,
}

pub async fn validate_order(order: &Order) -> Result<bool, String> {
    if order.amount > 0.0 {
        Ok(true)
    } else {
        Err("Invalid amount".to_string())
    }
}
