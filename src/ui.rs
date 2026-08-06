use ratatui::{
    layout::{Constraint, Direction, Layout},
    Frame,
};

use crate::app::{App, Screen};
use crate::pages::{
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
        Screen::Exiting => {}
    }

    let footer = Footer::new();
    footer.render(frame, layout[2], app);
}
