use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{App, FormMode, Screen};

pub fn update(app: &mut App, key_event: KeyEvent) {
    match key_event.code {
        // Global: quit
        KeyCode::Esc | KeyCode::Char('q') => match app.current_screen {
            Screen::ProductList => app.quit(),
            Screen::Exiting => {}
            _ => app.navigate(Screen::ProductList),
        },
        KeyCode::Char('c') | KeyCode::Char('C') if key_event.modifiers == KeyModifiers::CONTROL => {
            app.quit()
        }

        // Per-screen handling
        _ => match app.current_screen {
            Screen::ProductList => handle_product_list(app, key_event),
            Screen::ProductForm(_) => handle_product_form(app, key_event),
            Screen::ProductDetail(_) => handle_product_detail(app, key_event),
            Screen::DeleteConfirm(_) => handle_delete_confirm(app, key_event),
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
        KeyCode::Char('a') => app.navigate(Screen::ProductForm(FormMode::Add)),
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
        KeyCode::Enter => {
            let name = app.form.name.clone();
            let price: f64 = app.form.price.parse().unwrap_or(0.0);
            let desc = app.form.description.clone();

            if name.is_empty() {
                return;
            }

            match app.current_screen {
                Screen::ProductForm(FormMode::Add) => {
                    app.store.add(name, price, desc);
                }
                Screen::ProductForm(FormMode::Edit(id)) => {
                    app.store.update(id, name, price, desc);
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
        KeyCode::Char(c) => {
            match app.form.active_field {
                0 => app.form.name.push(c),
                1 => app.form.price.push(c),
                2 => app.form.description.push(c),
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
