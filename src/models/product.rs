#[derive(Debug, Clone)]
pub struct Product {
    pub id: usize,
    pub name: String,
    pub price: f64,
    pub description: String,
    pub category_id: Option<usize>,
}

impl Product {
    pub fn new(
        id: usize,
        name: String,
        price: f64,
        description: String,
        category_id: Option<usize>,
    ) -> Self {
        Self {
            id,
            name,
            price,
            description,
            category_id,
        }
    }
}
