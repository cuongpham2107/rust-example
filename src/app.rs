use ratatui::widgets::TableState;

use crate::store::product_store::ProductStore;

#[derive(Debug, PartialEq)]
pub enum Screen {
    ProductList,
    ProductForm(FormMode),
    ProductDetail(usize),
    DeleteConfirm(usize),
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
}

pub struct App {
    pub should_quit: bool,
    pub current_screen: Screen,
    pub form: FormState,
    pub store: ProductStore,
    pub list_state: TableState,
}

impl App {
    pub fn new() -> Self {
        let mut store = ProductStore::new();
        // Thêm vài sản phẩm mẫu
        store.add("iPhone 15".into(), 999.99, "Apple smartphone".into());
        store.add("MacBook Pro".into(), 1999.99, "Apple laptop".into());
        store.add(
            "AirPods Pro".into(),
            249.99,
            "Apple wireless earbuds".into(),
        );

        let mut list_state = TableState::default();
        list_state.select(Some(0));

        Self {
            should_quit: false,
            current_screen: Screen::ProductList,
            form: FormState::default(),
            store,
            list_state,
        }
    }

    pub fn tick(&self) {}

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn navigate(&mut self, screen: Screen) {
        if screen == Screen::ProductForm(FormMode::Add) {
            self.form = FormState::default();
        }
        self.current_screen = screen;
    }

    pub fn reset_form(&mut self) {
        self.form = FormState::default();
    }
}
