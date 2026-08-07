use ratatui::widgets::TableState;

use crate::store::{category_store::CategoryStore, product_store::ProductStore};

#[derive(Debug, PartialEq)]
pub enum Screen {
    ProductList,
    ProductForm(FormMode),
    ProductDetail(usize),
    DeleteConfirm(usize),
    CategoryList,
    CategoryForm(FormMode),
    CategoryDeleteConfirm(usize),
    CategorySelect,
    Exiting,
}

#[derive(Debug, PartialEq)]
pub enum FormMode {
    Add,
    Edit(usize),
}

#[derive(Debug, Default)]
pub struct FormState {
    pub name: String,
    pub price: String,
    pub description: String,
    pub active_field: usize, // 0 = name, 1 = price, 2 = description
    pub selected_category_id: Option<usize>,
}

#[derive(Debug, Default)]
pub struct CategoryFormState {
    pub name: String,
}

pub struct App {
    pub should_quit: bool,
    pub current_screen: Screen,
    pub previous_screen: Screen,
    pub form: FormState,
    pub category_form: CategoryFormState,
    pub store: ProductStore,
    pub category_store: CategoryStore,
    pub list_state: TableState,
    pub category_list_state: TableState,
}

impl App {
    pub fn new() -> Self {
        let mut category_store = CategoryStore::new();
        category_store.add("Điện thoại".into());
        category_store.add("Laptop".into());
        category_store.add("Phụ kiện".into());

        let mut store = ProductStore::new();
        store.add(
            "iPhone 15".into(),
            999.99,
            "Apple smartphone".into(),
            Some(0),
        );
        store.add(
            "MacBook Pro".into(),
            1999.99,
            "Apple laptop".into(),
            Some(1),
        );
        store.add(
            "AirPods Pro".into(),
            249.99,
            "Apple wireless earbuds".into(),
            Some(2),
        );

        let mut list_state = TableState::default();
        list_state.select(Some(0));

        let mut category_list_state = TableState::default();
        category_list_state.select(Some(0));

        Self {
            should_quit: false,
            current_screen: Screen::ProductList,
            previous_screen: Screen::ProductList,
            form: FormState::default(),
            category_form: CategoryFormState::default(),
            store,
            category_store,
            list_state,
            category_list_state,
        }
    }

    pub fn tick(&self) {}

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn navigate(&mut self, screen: Screen) {
        self.previous_screen = std::mem::replace(&mut self.current_screen, screen);
    }

    pub fn go_back(&mut self) {
        std::mem::swap(&mut self.current_screen, &mut self.previous_screen);
    }

    pub fn reset_form(&mut self) {
        self.form = FormState::default();
    }

    pub fn reset_category_form(&mut self) {
        self.category_form = CategoryFormState::default();
    }
}
