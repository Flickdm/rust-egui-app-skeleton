//! Application state: holds Model, Controller, and View.
//! Implements `eframe::App` to bridge frame callbacks → controller → model → view.

use eframe::egui;

use crate::controller::Controller;
use crate::model::Model;
use crate::view::{ThemeMode, View};

/// Top-level app struct holding all MVC layers.
pub(crate) struct MyApp {
    model: Model,
    controller: Controller,
    view: View,
}

impl MyApp {
    pub(crate) fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            model: Model::new(),
            controller: Controller::new(),
            view: View::new(),
        }
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, ctx: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // 1. View renders sidebar + content panels, returns events
        let events = self.view.ui(ctx, &mut self.model);

        // 2. Controller dispatches events to Model
        for event in events {
            self.controller.handle_event(&mut self.model, event);
        }

        // 3. Sync model theme back to view (after events, so toggles take effect)
        self.view.theme = if self.model.dark_mode {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
    }
}
