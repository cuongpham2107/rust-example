use crate::models::category::Category;

#[derive(Debug, Default)]
pub struct CategoryStore {
    categories: Vec<Category>,
    next_id: usize,
}

impl CategoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn list(&self) -> &[Category] {
        &self.categories
    }

    pub fn find_by_id(&self, id: usize) -> Option<&Category> {
        self.categories.iter().find(|c| c.id == id)
    }

    pub fn index_of(&self, id: usize) -> Option<usize> {
        self.categories.iter().position(|c| c.id == id)
    }

    pub fn add(&mut self, name: String) -> &Category {
        let id = self.next_id;
        self.next_id += 1;
        self.categories.push(Category::new(id, name));
        self.categories.last().unwrap()
    }

    pub fn update(&mut self, id: usize, name: String) -> bool {
        if let Some(idx) = self.index_of(id) {
            self.categories[idx] = Category::new(id, name);
            true
        } else {
            false
        }
    }

    pub fn delete(&mut self, id: usize) -> Option<Category> {
        if let Some(idx) = self.index_of(id) {
            Some(self.categories.remove(idx))
        } else {
            None
        }
    }
}
