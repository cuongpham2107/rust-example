#[derive(Debug, Clone)]
pub struct Product {
    pub id: usize,
    pub name: String,
    pub price: f64,
    pub description: String,
}

impl Product {
    pub fn new(id: usize, name: String, price: f64, description: String) -> Self {
        Self {
            id,
            name,
            price,
            description,
        }
    }
}
