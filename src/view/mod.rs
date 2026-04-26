//! View layer: all egui UI rendering code.
//!
//! Composes panels, windows, and widgets. Returns user actions as events
//! that the Controller in `app.rs` dispatches to the Model.

use eframe::egui;

use crate::model::Page;

/// Events produced by the View that the Controller handles.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ViewEvent {
    /// Navigate to the given page.
    Navigate(Page),
    /// Increment the counter by the given amount.
    Increment(i32),
    /// Reset the counter to zero.
    ResetCounter,
    /// Update the text input value.
    TextChanged(String),
    /// Toggle dark mode.
    ToggleDarkMode,
}

/// Represents a menu item in the left sidebar.
struct MenuItem {
    label: &'static str,
    page: Page,
    icon: &'static str,
}

impl MenuItem {
    const ALL: &'static [Self] = &[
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

/// View: handles all UI rendering with a left sidebar menu and right content area.
pub(crate) struct View {
    /// Current text input value.
    text_input: String,
}

impl View {
    /// Create a new view.
    pub(crate) fn new() -> Self {
        Self {
            text_input: String::new(),
        }
    }

    /// Main UI entry point called every frame.
    /// Returns any ViewEvents produced during this frame.
    #[allow(deprecated)]
    pub(crate) fn ui(&mut self, ctx: &egui::Context, model: &mut crate::model::Model) -> Vec<ViewEvent> {
        let mut events = Vec::new();

        // --- Left sidebar menu ---
        egui::Panel::left("sidebar").default_size(200.0).show(ctx, |ui| {
            ui.vertical(|ui| {
                ui.heading("egui App");
                ui.separator();

                for item in MenuItem::ALL {
                    let is_active = model.active_page == item.page;
                    let selected = ui
                        .selectable_label(is_active, format!("{} {}", item.icon, item.label))
                        .on_hover_text(item.label);

                    if selected.clicked() {
                        events.push(ViewEvent::Navigate(item.page));
                    }
                }

                ui.separator();
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.label("egui MVC Skeleton");
                });
            });
        });

        // --- Central content area ---
        egui::CentralPanel::default().show(ctx, |ui| {
            match model.active_page {
                Page::Home => Self::render_home(ui),
                Page::Counter => Self::render_counter(ui, model, &mut events, &mut self.text_input),
                Page::Settings => Self::render_settings(ui, model, &mut events),
            }
        });

        events
    }

    /// Render the Home page content.
    fn render_home(ui: &mut egui::Ui) {
        ui.heading("Home");
        ui.separator();
        ui.label("Welcome to the egui MVC Skeleton application.");
        ui.label("Use the left sidebar to navigate between sections.");

        ui.separator();
        ui.heading("Architecture Overview");
        ui.label("This app follows the Model-View-Controller pattern:");

        ui.vertical(|ui| {
            ui.indent("model", |ui| {
                ui.label("• Data structures & business logic");
                ui.label("• No egui imports");
                ui.label("• Page state, settings, domain data");
            });
            ui.indent("controller", |ui| {
                ui.label("• Event handling & model mutations");
                ui.label("• Bridges View ↔ Model");
            });
            ui.indent("view", |ui| {
                ui.label("• Left sidebar menu + right content panels");
                ui.label("• No direct model mutation");
            });
        });

        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.label("Built with egui 0.34 + eframe");
        });
    }

    /// Render the Counter page content.
    fn render_counter(
        ui: &mut egui::Ui,
        model: &mut crate::model::Model,
        events: &mut Vec<ViewEvent>,
        text_input: &mut String,
    ) {
        ui.heading("Counter");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Value:");
            ui.label(egui::RichText::new(format!("{}", model.counter)).size(32.0).color(egui::Color32::BLUE));
        });

        ui.horizontal(|ui| {
            if ui.button("Increment +1").clicked() {
                events.push(ViewEvent::Increment(1));
            }
            if ui.button("Decrement -1").clicked() {
                events.push(ViewEvent::Increment(-1));
            }
            if ui.button("Reset").clicked() {
                events.push(ViewEvent::ResetCounter);
            }
        });

        ui.separator();
        ui.heading("Text Input");
        ui.text_edit_singleline(text_input);
        if !text_input.is_empty() {
            events.push(ViewEvent::TextChanged(text_input.clone()));
        }
    }

    /// Render the Settings page content.
    fn render_settings(ui: &mut egui::Ui, model: &mut crate::model::Model, events: &mut Vec<ViewEvent>) {
        ui.heading("Settings");
        ui.separator();

        ui.checkbox(&mut model.dark_mode, "Dark Mode")
            .on_hover_text("Toggle dark mode appearance");
        if ui.button("Toggle via Event").clicked() {
            events.push(ViewEvent::ToggleDarkMode);
        }

        ui.separator();
        ui.heading("About");
        ui.label("This settings panel demonstrates model state management.");
        ui.label(format!("Current mode: {}", if model.dark_mode { "Dark" } else { "Light" }));
    }
}
