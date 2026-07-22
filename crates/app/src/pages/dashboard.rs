use gpui::*;
use gpui_component::IconName;
use components::{PageHeader, StatCard};

pub struct DashboardPage;

impl DashboardPage {
    pub fn new() -> Self {
        Self
    }
}

impl Render for DashboardPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_8()
            .child(PageHeader::new("Dashboard", "Overview of your application metrics"))
            .child(
                div()
                    .flex()
                    .gap_4()
                    .child(StatCard::new("Total Users", "2,847", IconName::User).with_trend("↑ 12% from last month"))
                    .child(StatCard::new("Revenue", "$48,350", IconName::ChartPie).with_trend("↑ 8% from last month"))
                    .child(StatCard::new("Active Now", "573", IconName::Heart).with_trend("↓ 3% from last hour")),
            )
    }
}
