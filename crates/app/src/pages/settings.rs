use gpui::*;
use components::PageHeader;

pub struct SettingsPage;

impl SettingsPage {
    pub fn new() -> Self {
        Self
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_8()
            .child(PageHeader::new("Settings", "Configure your application preferences"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(setting_group("General", &["Language", "Timezone", "Date Format"]))
                    .child(setting_group("Notifications", &["Email", "Push", "Desktop"])),
            )
    }
}

fn setting_group(title: &str, items: &[&str]) -> impl IntoElement {
    div()
        .rounded_lg()
        .border_1()
        .p_4()
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .mb_3()
                .child(title.to_string()),
        )
        .child(
            div().flex().flex_col().gap_2().children(
                items.iter().map(|item| {
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .p_2()
                        .rounded_md()
                        .child(item.to_string())
                        .child(
                            div()
                                .text_sm()
                                .text_color(gpui::hsla(0.0, 0.0, 0.0, 0.5))
                                .child("Configure"),
                        )
                }),
            ),
        )
}
