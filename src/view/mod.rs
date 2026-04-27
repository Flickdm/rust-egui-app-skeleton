//! View layer: all egui UI rendering code.
//!
//! Composes panels, windows, and widgets. Returns user actions as events
//! that the Controller in `app.rs` dispatches to the Model.

mod event;
mod menu;
mod theme_mode;
mod theme;
pub(crate) mod panels;

pub(crate) use event::ViewEvent;
pub(crate) use theme_mode::ThemeMode;

use eframe::egui;

use self::panels::{top_bar, sidebar, home, counter, settings};

/// View: handles all UI rendering with a left sidebar menu and right content area.
pub(crate) struct View {
    /// Current text input value.
    text_input: String,
    /// Current theme mode.
    pub(crate) theme: ThemeMode,
}

impl View {
    /// Create a new view.
    pub(crate) fn new() -> Self {
        Self {
            text_input: String::new(),
            theme: ThemeMode::Dark,
        }
    }

    /// Main UI entry point called every frame.
    /// Returns any ViewEvents produced during this frame.
    pub(crate) fn ui(&mut self, ui: &mut egui::Ui, model: &mut crate::model::Model) -> Vec<ViewEvent> {
        let mut events = Vec::new();
        // Apply theme colors to the context
        self.apply_theme(ui.ctx());

        // --- Top bar ---
        #[allow(deprecated)]
        egui::Panel::top("top_bar").show(ui.ctx(), |ui| {
            top_bar::render_top_bar(ui, self.theme, &mut events);
        });

        // --- Side panel ---
        #[allow(deprecated)]
        egui::Panel::left("sidebar").default_size(200.0).show(ui.ctx(), |ui| {
            sidebar::render_sidebar(ui, self.theme, model, &mut events);
        });

        // --- Central content area ---
        let central_fill = match self.theme {
            ThemeMode::Dark => self::theme::MolokaiColors::new().panel_bg,
            ThemeMode::Light => self::theme::SolarizedColors::new().bg,
        };

        #[allow(deprecated)]
        egui::CentralPanel::default().frame(
            egui::Frame::default()
                .fill(central_fill)
                .inner_margin(egui::Margin::same(16))
        ).show(ui.ctx(), |ui| {
            match model.active_page {
                crate::model::Page::Home => home::render_home(ui),
                crate::model::Page::Counter => counter::render_counter(ui, model, &mut events, &mut self.text_input, self.theme),
                crate::model::Page::Settings => settings::render_settings(ui, model, &mut events, self.theme),
            }
        });

        events
    }

    /// Apply the current theme colors to the egui context.
    fn apply_theme(&self, ctx: &egui::Context) {
        let mut style = egui::Style::default();

        match self.theme {
            ThemeMode::Dark => {
                let c = self::theme::MolokaiColors::new();
                style.visuals.dark_mode = true;
                style.visuals.extreme_bg_color = c.bg;
                style.visuals.faint_bg_color = egui::Color32::from_rgb(30, 30, 45);
                style.visuals.hyperlink_color = c.accent;
                style.visuals.weak_text_color = Some(c.text_dim);
                style.visuals.override_text_color = Some(c.text);
                style.visuals.text_edit_bg_color = Some(c.panel_bg);
                style.visuals.window_fill = c.panel_bg;
                style.visuals.window_corner_radius = egui::CornerRadius::same(6);
                style.visuals.window_shadow = egui::Shadow {
                    color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 80),
                    offset: [0, 4],
                    blur: 12,
                    spread: 0,
                };
                style.visuals.window_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 60, 80));
                // Panel backgrounds
                style.visuals.panel_fill = c.panel_bg;
                // Style the widgets
                style.visuals.widgets.noninteractive.bg_fill = c.panel_bg;
                style.visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, c.text);
                style.visuals.widgets.inactive.bg_fill = c.button_bg;
                style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, c.text);
                style.visuals.widgets.hovered.bg_fill = c.button_hover;
                style.visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, c.accent_hover);
                style.visuals.widgets.active.bg_fill = c.highlight;
                style.visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, c.accent);
            }
            ThemeMode::Light => {
                let c = self::theme::SolarizedColors::new();
                style.visuals.dark_mode = false;
                // Background colors - these are the key ones that control the overall look
                style.visuals.extreme_bg_color = c.bg;
                style.visuals.faint_bg_color = egui::Color32::from_rgb(235, 235, 245);
                style.visuals.hyperlink_color = c.accent;
                style.visuals.weak_text_color = Some(c.text_dim);
                style.visuals.override_text_color = Some(c.text);
                style.visuals.text_edit_bg_color = Some(c.panel_bg);
                // Window backgrounds
                style.visuals.window_fill = c.bg;
                style.visuals.window_corner_radius = egui::CornerRadius::same(6);
                style.visuals.window_shadow = egui::Shadow {
                    color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 30),
                    offset: [0, 4],
                    blur: 12,
                    spread: 0,
                };
                style.visuals.window_stroke = egui::Stroke::new(1.0, c.border);
                // Panel backgrounds
                style.visuals.panel_fill = c.bg;
                // Widget states - use darker backgrounds for visibility in light mode
                style.visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(225, 218, 195);
                style.visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, c.text);
                style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, c.border);
                style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(225, 218, 195);
                style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, c.text);
                style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, c.border);
                style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(215, 208, 180);
                style.visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, c.accent);
                style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, c.accent);
                style.visuals.widgets.active.bg_fill = c.accent;
                style.visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, egui::Color32::WHITE);
                style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.5, c.accent);
                // Ensure sidebar panel uses the correct background
                style.visuals.extreme_bg_color = c.bg;
            }
        }

        ctx.set_global_style(style);
    }
}

