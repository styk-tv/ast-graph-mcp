// Sample old version for testing

pub fn process_order(id: u64) -> bool {
    println!("Processing order {}", id);
    true
}

pub struct Order {
    pub id: u64,
    pub amount: f64,
}

pub enum OrderStatus {
    Pending,
    Processing,
    Completed,
    Cancelled,
}

pub fn validate_order(order: &Order) -> bool {
    order.amount > 0.0
}
