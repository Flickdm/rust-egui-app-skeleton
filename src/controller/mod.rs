//! Controller layer: bridges events to model mutations.
//!
//! Handles user interactions and executes commands on the Model.

use crate::model::Model;
use crate::view::ViewEvent;

/// Controller: processes events and delegates to Model.
pub(crate) struct Controller;

impl Controller {
    /// Create a new controller.
    pub(crate) fn new() -> Self {
        Self
    }

    /// Dispatch a ViewEvent to the Model.
    pub(crate) fn handle_event(&self, model: &mut Model, event: ViewEvent) {
        match &event {
            ViewEvent::ToggleDarkMode => {
                // handled below
            }
            _ => {}
        }
        match event {
            ViewEvent::Navigate(page) => model.navigate(page),
            ViewEvent::Increment(amount) => model.increment(amount),
            ViewEvent::ResetCounter => model.reset_counter(),
            ViewEvent::TextChanged(text) => model.set_text(text),
            ViewEvent::ToggleDarkMode => model.toggle_dark_mode(),
        }
    }
}
