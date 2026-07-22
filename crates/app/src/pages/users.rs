use gpui::*;
use components::PageHeader;

pub struct UsersPage;

impl UsersPage {
    pub fn new() -> Self {
        Self
    }
}

impl Render for UsersPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_8()
            .child(PageHeader::new("Users", "Manage user accounts and permissions"))
            .child(
                // Simple user list placeholder
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(user_row("Alice Johnson", "alice@example.com", "Admin"))
                    .child(user_row("Bob Smith", "bob@example.com", "Editor"))
                    .child(user_row("Carol White", "carol@example.com", "Viewer")),
            )
    }
}

fn user_row(
    name: impl Into<SharedString>,
    email: impl Into<SharedString>,
    role: impl Into<SharedString>,
) -> impl IntoElement {
    div()
        .rounded_md()
        .border_1()
        .p_4()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().font_weight(FontWeight::MEDIUM).child(name.into()))
                .child(
                    div()
                        .text_sm()
                        .text_color(gpui::hsla(0.0, 0.0, 0.0, 0.5))
                        .child(email.into()),
                ),
        )
        .child(
            div()
                .rounded_full()
                .px_3()
                .py_1()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .bg(gpui::hsla(210.0, 0.8, 0.5, 0.15))
                .child(role.into()),
        )
}
