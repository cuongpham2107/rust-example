use gpui::*;
use components::PageHeader;

pub struct AnalyticsPage;

impl AnalyticsPage {
    pub fn new() -> Self {
        Self
    }
}

impl Render for AnalyticsPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_8()
            .child(PageHeader::new("Analytics", "Detailed insights and data trends"))
            .child(
                div()
                    .rounded_lg()
                    .border_1()
                    .p_8()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .text_center()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Charts & Graphs"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .mt_2()
                                    .text_color(gpui::hsla(0.0, 0.0, 0.0, 0.5))
                                    .child("Analytics visualization coming soon"),
                            ),
                    ),
            )
    }
}
