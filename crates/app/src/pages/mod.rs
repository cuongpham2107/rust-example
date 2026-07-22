pub mod analytics;
pub mod dashboard;
pub mod keyboard;
pub mod settings;
pub mod users;

/// All known page identifiers. Each sidebar item maps to one of these.
#[derive(Clone, PartialEq)]
pub enum Page {
    Dashboard,
    Analytics,
    Users,
    Settings,
    Keyboard,
    Unknown,
}

impl Page {
    /// Convert a sidebar item id into a Page.
    pub fn from_id(id: &str) -> Self {
        match id {
            "dashboard" => Page::Dashboard,
            "analytics" => Page::Analytics,
            "users" => Page::Users,
            "settings" => Page::Settings,
            "keyboard" => Page::Keyboard,
            _ => Page::Unknown,
        }
    }
}
