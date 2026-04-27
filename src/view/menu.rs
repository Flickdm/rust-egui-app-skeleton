use crate::model::Page;

/// Represents a menu item in the left sidebar.
pub(crate) struct MenuItem {
    pub(crate) label: &'static str,
    pub(crate) page: Page,
    pub(crate) icon: &'static str,
}

impl MenuItem {
    pub(crate) const ALL: &'static [Self] = &[
        Self {
            label: "Home",
            page: Page::Home,
            icon: "\u{1F3E0}", // house
        },
        Self {
            label: "Counter",
            page: Page::Counter,
            icon: "\u{23F1}", // counter
        },
        Self {
            label: "Settings",
            page: Page::Settings,
            icon: "\u{2699}", // gear
        },
    ];
}
