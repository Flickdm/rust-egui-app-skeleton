//! Model layer: domain data structures and business logic.
//!
//! This module contains pure data types and computation — no egui imports.

/// The currently selected page/section in the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Page {
    #[default]
    Home,
    Counter,
    Settings,
}

/// Core application state. All mutable app data lives here.
pub(crate) struct Model {
    /// The currently active page.
    pub(crate) active_page: Page,
    /// Example counter to demonstrate model state.
    pub(crate) counter: i32,
    /// Example text input state.
    pub(crate) text_input: String,
    /// Example settings toggle.
    pub(crate) dark_mode: bool,
}

/// Default to dark mode.
impl Default for Model {
    fn default() -> Self {
        Self {
            active_page: Page::Home,
            counter: 0,
            text_input: String::new(),
            dark_mode: true,
        }
    }
}

impl Model {
    /// Create a new default model.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Navigate to the given page.
    pub(crate) fn navigate(&mut self, page: Page) {
        self.active_page = page;
    }

    /// Increment the counter by the given amount.
    pub(crate) fn increment(&mut self, amount: i32) {
        self.counter += amount;
    }

    /// Reset the counter to zero.
    pub(crate) fn reset_counter(&mut self) {
        self.counter = 0;
    }

    /// Set the text input value.
    pub(crate) fn set_text(&mut self, text: String) {
        self.text_input = text;
    }

    /// Toggle dark mode setting.
    pub(crate) fn toggle_dark_mode(&mut self) {
        self.dark_mode = !self.dark_mode;
    }
}
