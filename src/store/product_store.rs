use crate::models::product::Product;

#[derive(Debug, Default)]
pub struct ProductStore {
    products: Vec<Product>,
    next_id: usize,
}

impl ProductStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn list(&self) -> &[Product] {
        &self.products
    }

    pub fn find_by_id(&self, id: usize) -> Option<&Product> {
        self.products.iter().find(|p| p.id == id)
    }

    pub fn index_of(&self, id: usize) -> Option<usize> {
        self.products.iter().position(|p| p.id == id)
    }

    pub fn add(
        &mut self,
        name: String,
        price: f64,
        description: String,
        category_id: Option<usize>,
    ) -> &Product {
        let id = self.next_id;
        self.next_id += 1;
        let product = Product::new(id, name, price, description, category_id);
        self.products.push(product);
        self.products.last().unwrap()
    }

    pub fn update(
        &mut self,
        id: usize,
        name: String,
        price: f64,
        description: String,
        category_id: Option<usize>,
    ) -> bool {
        if let Some(idx) = self.index_of(id) {
            self.products[idx] = Product::new(id, name, price, description, category_id);
            true
        } else {
            false
        }
    }

    pub fn delete(&mut self, id: usize) -> Option<Product> {
        if let Some(idx) = self.index_of(id) {
            Some(self.products.remove(idx))
        } else {
            None
        }
    }
}
