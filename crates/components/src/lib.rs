#[allow(unused_imports)]
use gpui::*;
use gpui_component::IconName;

// ── PageHeader ──────────────────────────────────────────────

/// A consistent page header used across all pages.
#[derive(IntoElement)]
pub struct PageHeader {
    pub title: SharedString,
    pub description: SharedString,
}

impl PageHeader {
    pub fn new(title: impl Into<SharedString>, description: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
        }
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .mb_6()
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .child(self.title),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(muted_foreground())
                    .mt_1()
                    .child(self.description),
            )
    }
}

// ── StatCard ────────────────────────────────────────────────

/// A card displaying a single statistic (e.g. "Total Users", "Revenue").
#[derive(IntoElement)]
pub struct StatCard {
    pub title: SharedString,
    pub value: SharedString,
    pub icon: IconName,
    pub trend: Option<SharedString>,
}

impl StatCard {
    pub fn new(
        title: impl Into<SharedString>,
        value: impl Into<SharedString>,
        icon: IconName,
    ) -> Self {
        Self {
            title: title.into(),
            value: value.into(),
            icon,
            trend: None,
        }
    }

    pub fn with_trend(mut self, trend: impl Into<SharedString>) -> Self {
        self.trend = Some(trend.into());
        self
    }
}

impl RenderOnce for StatCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let trend = self.trend.clone();
        let mut card = div()
            .rounded_lg()
            .border_1()
            .border_color(border_color())
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted_foreground())
                            .child(self.title),
                    )
                    .child(self.icon),
            )
            .child(
                div()
                    .text_3xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.value),
            );

        if let Some(t) = trend {
            card = card.child(div().text_xs().text_color(muted_foreground()).child(t));
        }

        card
    }
}

// ── Color helpers ───────────────────────────────────────────

/// Muted foreground color — a semi-transparent black.
pub fn muted_foreground() -> Hsla {
    hsla(0.0, 0.0, 0.0, 0.5)
}

/// Subtle border color.
pub fn border_color() -> Hsla {
    hsla(0.0, 0.0, 0.0, 0.12)
}
