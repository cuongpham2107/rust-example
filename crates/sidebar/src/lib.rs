use gpui::*;
use gpui_component::{
    sidebar::{
        Sidebar as GpuiSidebar, SidebarFooter, SidebarGroup, SidebarHeader, SidebarMenu,
        SidebarMenuItem,
    },
    IconName, Side,
};

/// A navigation item in the sidebar.
pub struct NavItem {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: IconName,
}

impl NavItem {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: IconName,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
        }
    }
}

/// A reusable sidebar view with navigation items, collapsible toggle,
/// and active-item tracking.
pub struct AppSidebar {
    /// Currently selected item id.
    pub selected: SharedString,
    /// Whether the sidebar is collapsed.
    pub collapsed: bool,
    /// The list of navigation items.
    pub items: Vec<NavItem>,
    /// Sidebar header title.
    pub title: SharedString,
    /// Sidebar footer text (e.g. user name or version).
    pub footer_text: SharedString,
    /// Whether the sidebar is collapsible.
    pub collapsible: bool,
    /// Which side of the window the sidebar appears on.
    pub side: Side,
}

impl AppSidebar {
    /// Create a new sidebar with default settings.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            selected: SharedString::default(),
            collapsed: false,
            items: Vec::new(),
            title: title.into(),
            footer_text: SharedString::default(),
            collapsible: true,
            side: Side::Left,
        }
    }

    /// Set the navigation items.
    pub fn with_items(mut self, items: Vec<NavItem>) -> Self {
        self.items = items;
        self
    }

    /// Set the footer text.
    pub fn with_footer(mut self, text: impl Into<SharedString>) -> Self {
        self.footer_text = text.into();
        self
    }
}

impl Render for AppSidebar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.clone();

        let mut sidebar = GpuiSidebar::new("app-sidebar")
            .collapsed(self.collapsed)
            .collapsible(self.collapsible)
            .side(self.side)
            .header(SidebarHeader::new().child(self.title.clone()))
            .child(
                SidebarGroup::new("Navigation").child(
                    SidebarMenu::new().children(
                        self.items
                            .iter()
                            .map(|item| {
                                let id = item.id.clone();
                                let is_active = selected == id;

                                SidebarMenuItem::new(item.label.clone())
                                    .icon(item.icon.clone())
                                    .active(is_active)
                                    .on_click({
                                        let id = id.clone();
                                        cx.listener(move |this, _, _, cx| {
                                            this.selected = id.clone();
                                            cx.notify();
                                        })
                                    })
                            })
                            .collect::<Vec<_>>(),
                    ),
                ),
            );

        if !self.footer_text.is_empty() {
            sidebar = sidebar.footer(SidebarFooter::new().child(self.footer_text.clone()));
        }

        sidebar
    }
}
