use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{App, FormMode, Screen};

pub fn update(app: &mut App, key_event: KeyEvent) {
    match key_event.code {
        // Global: quit / back
        KeyCode::Esc | KeyCode::Char('q') => match app.current_screen {
            Screen::ProductList => app.quit(),
            Screen::Exiting => {}
            Screen::ProductForm(_) | Screen::CategorySelect => {
                app.reset_form();
                app.navigate(Screen::ProductList);
            }
            Screen::CategoryList | Screen::CategoryForm(_) | Screen::CategoryDeleteConfirm(_) => {
                app.navigate(Screen::ProductList);
            }
            _ => app.navigate(Screen::ProductList),
        },
        KeyCode::Char('c') | KeyCode::Char('C') if key_event.modifiers == KeyModifiers::CONTROL => {
            app.quit()
        }

        _ => match app.current_screen {
            Screen::ProductList => handle_product_list(app, key_event),
            Screen::ProductForm(_) => handle_product_form(app, key_event),
            Screen::ProductDetail(_) => handle_product_detail(app, key_event),
            Screen::DeleteConfirm(_) => handle_delete_confirm(app, key_event),
            Screen::CategoryList => handle_category_list(app, key_event),
            Screen::CategoryForm(_) => handle_category_form(app, key_event),
            Screen::CategoryDeleteConfirm(_) => handle_category_delete_confirm(app, key_event),
            Screen::CategorySelect => handle_category_select(app, key_event),
            Screen::Exiting => {}
        },
    }
}

fn handle_product_list(app: &mut App, key: KeyEvent) {
    let len = app.store.list().len();
    match key.code {
        KeyCode::Char('j') | KeyCode::Down => {
            if len > 0 {
                let i = app.list_state.selected().map_or(0, |i| (i + 1).min(len - 1));
                app.list_state.select(Some(i));
            }
        }
        KeyCode::Char('k') | KeyCode::Up => {
            let i = app.list_state.selected().map_or(0, |i| i.saturating_sub(1));
            app.list_state.select(Some(i));
        }
        KeyCode::Char('a') => {
            app.reset_form();
            app.navigate(Screen::ProductForm(FormMode::Add));
        }
        KeyCode::Char('c') => {
            app.category_list_state.select(Some(0));
            app.navigate(Screen::CategoryList);
        }
        KeyCode::Enter => {
            if let Some(idx) = app.list_state.selected() {
                if let Some(product) = app.store.list().get(idx) {
                    app.navigate(Screen::ProductDetail(product.id));
                }
            }
        }
        _ => {}
    }
}

fn handle_product_form(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Tab => {
            app.form.active_field = (app.form.active_field + 1) % 3;
        }
        KeyCode::BackTab => {
            app.form.active_field = (app.form.active_field + 2) % 3;
        }
        KeyCode::Char('c') => {
            // Mở popup chọn danh mục
            app.category_list_state.select(Some(0));
            app.navigate(Screen::CategorySelect);
        }
        KeyCode::Enter => {
            let name = app.form.name.clone();
            let price: f64 = app.form.price.parse().unwrap_or(0.0);
            let desc = app.form.description.clone();
            let cat_id = app.form.selected_category_id;

            if name.is_empty() {
                return;
            }

            match app.current_screen {
                Screen::ProductForm(FormMode::Add) => {
                    app.store.add(name, price, desc, cat_id);
                }
                Screen::ProductForm(FormMode::Edit(id)) => {
                    app.store.update(id, name, price, desc, cat_id);
                }
                _ => {}
            }
            app.navigate(Screen::ProductList);
        }
        KeyCode::Backspace => {
            match app.form.active_field {
                0 => {
                    app.form.name.pop();
                }
                1 => {
                    app.form.price.pop();
                }
                2 => {
                    app.form.description.pop();
                }
                _ => {}
            }
        }
        KeyCode::Char(ch) => {
            match app.form.active_field {
                0 => app.form.name.push(ch),
                1 => app.form.price.push(ch),
                2 => app.form.description.push(ch),
                _ => {}
            }
        }
        _ => {}
    }
}

fn handle_product_detail(app: &mut App, key: KeyEvent) {
    let id = match app.current_screen {
        Screen::ProductDetail(id) => id,
        _ => return,
    };
    match key.code {
        KeyCode::Char('e') => {
            if let Some(p) = app.store.find_by_id(id) {
                app.form.name = p.name.clone();
                app.form.price = format!("{:.2}", p.price);
                app.form.description = p.description.clone();
                app.form.selected_category_id = p.category_id;
                app.form.active_field = 0;
                app.navigate(Screen::ProductForm(FormMode::Edit(id)));
            }
        }
        KeyCode::Char('d') => app.navigate(Screen::DeleteConfirm(id)),
        _ => {}
    }
}

fn handle_delete_confirm(app: &mut App, key: KeyEvent) {
    let id = match app.current_screen {
        Screen::DeleteConfirm(id) => id,
        _ => return,
    };
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            app.store.delete(id);
            app.navigate(Screen::ProductList);
        }
        KeyCode::Char('n') | KeyCode::Char('N') => app.navigate(Screen::ProductDetail(id)),
        _ => {}
    }
}

// === CATEGORY HANDLERS ===

fn handle_category_list(app: &mut App, key: KeyEvent) {
    let len = app.category_store.list().len();
    match key.code {
        KeyCode::Char('j') | KeyCode::Down => {
            if len > 0 {
                let i = app
                    .category_list_state
                    .selected()
                    .map_or(0, |i| (i + 1).min(len - 1));
                app.category_list_state.select(Some(i));
            }
        }
        KeyCode::Char('k') | KeyCode::Up => {
            let i = app.category_list_state.selected().map_or(0, |i| i.saturating_sub(1));
            app.category_list_state.select(Some(i));
        }
        KeyCode::Char('a') => {
            app.reset_category_form();
            app.navigate(Screen::CategoryForm(FormMode::Add));
        }
        KeyCode::Enter => {
            if let Some(idx) = app.category_list_state.selected() {
                if let Some(cat) = app.category_store.list().get(idx) {
                    let id = cat.id;
                    app.category_form.name = cat.name.clone();
                    app.navigate(Screen::CategoryForm(FormMode::Edit(id)));
                }
            }
        }
        KeyCode::Char('d') => {
            if let Some(idx) = app.category_list_state.selected() {
                if let Some(cat) = app.category_store.list().get(idx) {
                    app.navigate(Screen::CategoryDeleteConfirm(cat.id));
                }
            }
        }
        _ => {}
    }
}

fn handle_category_form(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Enter => {
            let name = app.category_form.name.clone();
            if name.is_empty() {
                return;
            }
            match app.current_screen {
                Screen::CategoryForm(FormMode::Add) => {
                    app.category_store.add(name);
                }
                Screen::CategoryForm(FormMode::Edit(id)) => {
                    app.category_store.update(id, name);
                }
                _ => {}
            }
            app.navigate(Screen::CategoryList);
        }
        KeyCode::Backspace => {
            app.category_form.name.pop();
        }
        KeyCode::Char(ch) => {
            app.category_form.name.push(ch);
        }
        _ => {}
    }
}

fn handle_category_delete_confirm(app: &mut App, key: KeyEvent) {
    let id = match app.current_screen {
        Screen::CategoryDeleteConfirm(id) => id,
        _ => return,
    };
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            app.category_store.delete(id);
            app.navigate(Screen::CategoryList);
        }
        KeyCode::Char('n') | KeyCode::Char('N') => app.navigate(Screen::CategoryList),
        _ => {}
    }
}

fn handle_category_select(app: &mut App, key: KeyEvent) {
    let len = app.category_store.list().len();
    match key.code {
        KeyCode::Char('j') | KeyCode::Down => {
            if len > 0 {
                let i = app
                    .category_list_state
                    .selected()
                    .map_or(0, |i| (i + 1).min(len - 1));
                app.category_list_state.select(Some(i));
            }
        }
        KeyCode::Char('k') | KeyCode::Up => {
            let i = app.category_list_state.selected().map_or(0, |i| i.saturating_sub(1));
            app.category_list_state.select(Some(i));
        }
        KeyCode::Enter => {
            if let Some(idx) = app.category_list_state.selected() {
                if let Some(cat) = app.category_store.list().get(idx) {
                    app.form.selected_category_id = Some(cat.id);
                }
            }
            app.go_back();
        }
        _ => {}
    }
}
