#[derive(Debug, Clone)]
pub struct Category {
    pub id: usize,
    pub name: String,
}

impl Category {
    pub fn new(id: usize, name: String) -> Self {
        Self { id, name }
    }
}
