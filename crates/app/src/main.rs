mod pages;

use gpui::prelude::*;
use gpui::*;
use gpui_component::{IconName, Root, Theme, ThemeRegistry};
use pages::Page;
use sidebar::{AppSidebar, NavItem};
use std::path::PathBuf;

struct Example {
    sidebar: Entity<AppSidebar>,
}

impl Example {
    fn render_page(
        &self,
        page: &Page,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        match page {
            Page::Dashboard => {
                let page = cx.new(|_| pages::dashboard::DashboardPage::new());
                page.into_any_element()
            }
            Page::Analytics => {
                let page = cx.new(|_| pages::analytics::AnalyticsPage::new());
                page.into_any_element()
            }
            Page::Users => {
                let page = cx.new(|_| pages::users::UsersPage::new());
                page.into_any_element()
            }
            Page::Settings => {
                let page = cx.new(|_| pages::settings::SettingsPage::new());
                page.into_any_element()
            }
            Page::Unknown => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child("Select a page from the sidebar")
                .into_any_element(),
        }
    }
}

impl Render for Example {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.sidebar.read(cx).selected.clone();
        let page = Page::from_id(&selected);

        div().flex().size_full().child(self.sidebar.clone()).child(
            div()
                .size_full()
                .bg(rgb(0xf8f9fa))
                .child(self.render_page(&page, window, cx)),
        )
    }
}

fn main() {
    gpui_platform::application().run(move |cx| {
        // This must be called before using any GPUI Component features.
        gpui_component::init(cx);
        init(cx);

        cx.spawn(async move |cx| {
            cx.open_window(WindowOptions::default(), |window, cx| {
                // Create the sidebar entity
                let sidebar = cx.new(|_| {
                    AppSidebar::new("My App")
                        .with_items(vec![
                            NavItem::new("dashboard", "Dashboard", IconName::LayoutDashboard),
                            NavItem::new("analytics", "Analytics", IconName::ChartPie),
                            NavItem::new("users", "Users", IconName::User),
                            NavItem::new("settings", "Settings", IconName::Settings),
                        ])
                        .with_footer("v0.1.0")
                });

                let view = cx.new({
                    let sidebar = sidebar.clone();
                    move |cx: &mut Context<Example>| {
                        // Re-render Example whenever the sidebar changes.
                        cx.observe(&sidebar, |_, _, cx| {
                            cx.notify();
                        })
                        .detach();

                        Example {
                            sidebar: sidebar.clone(),
                        }
                    }
                });

                // This first level on the window, should be a Root.
                cx.new(|cx| Root::new(view, window, cx))
            })
            .expect("Failed to open window");
        })
        .detach();
    });
}

pub fn init(cx: &mut App) {
    let theme_name = SharedString::from("Ayu Light");
    // Load and watch themes from ./themes directory
    if let Err(err) = ThemeRegistry::watch_dir(PathBuf::from("./themes"), cx, move |cx| {
        if let Some(theme) = ThemeRegistry::global(cx).themes().get(&theme_name).cloned() {
            Theme::global_mut(cx).apply_config(&theme);
        }
    }) {
        eprintln!("Failed to watch themes directory: {}", err);
    }
}
