use ratatui::{
    layout::{Constraint, Direction, Layout},
    Frame,
};

use crate::app::{App, Screen};
use crate::pages::{
    category_form::CategoryForm, category_list::CategoryList,
    category_select::CategorySelect, delete_category_confirm::DeleteCategoryConfirm,
    delete_confirm::DeleteConfirm, product_detail::ProductDetail, product_form::ProductForm,
    product_list::ProductList,
};
use crate::widgets::{footer::Footer, header::Header};

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0), Constraint::Length(3)])
        .split(frame.area());

    let header = Header::new();
    header.render(frame, layout[0]);

    match app.current_screen {
        Screen::ProductList => {
            ProductList::render(frame, layout[1], app);
        }
        Screen::ProductForm(_) => {
            let form = ProductForm::new();
            form.render(frame, layout[1], app);
        }
        Screen::ProductDetail(_) => {
            let detail = ProductDetail::new();
            detail.render(frame, layout[1], app);
        }
        Screen::DeleteConfirm(_) => {
            let confirm = DeleteConfirm::new();
            confirm.render(frame, layout[1], app);
        }
        Screen::CategoryList => {
            CategoryList::render(frame, layout[1], app);
        }
        Screen::CategoryForm(_) => {
            let form = CategoryForm::new();
            form.render(frame, layout[1], app);
        }
        Screen::CategoryDeleteConfirm(_) => {
            let confirm = DeleteCategoryConfirm::new();
            confirm.render(frame, layout[1], app);
        }
        Screen::CategorySelect => {
            CategorySelect::render(frame, layout[1], app);
        }
        Screen::Exiting => {}
    }

    let footer = Footer::new();
    footer.render(frame, layout[2], app);
}
