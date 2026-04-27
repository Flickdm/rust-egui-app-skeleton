use eframe::egui;

use crate::view::{ThemeMode, ViewEvent};
use crate::view::theme::{MolokaiColors, SolarizedColors};

/// Render the Settings page content.
pub(crate) fn render_settings(
    ui: &mut egui::Ui,
    model: &mut crate::model::Model,
    events: &mut Vec<ViewEvent>,
    theme: ThemeMode,
) {
    let (button_bg, _) = match theme {
        ThemeMode::Dark => {
            let c = MolokaiColors::new();
            (c.button_bg, c.text_dim)
        }
        ThemeMode::Light => {
            let c = SolarizedColors::new();
            (egui::Color32::from_rgb(225, 218, 195), c.text_dim)
        }
    };

    ui.heading("Settings");
    ui.separator();

    ui.checkbox(&mut model.dark_mode, "Dark Mode")
        .on_hover_text("Toggle dark mode appearance");
    if ui.add(egui::Button::new("Toggle via Event").fill(button_bg).min_size(egui::vec2(160.0, 28.0))).clicked() {
        events.push(ViewEvent::ToggleDarkMode);
    }

    ui.separator();
    ui.heading("About");
    ui.label("This settings panel demonstrates model state management.");
    ui.label(format!("Current mode: {}", if model.dark_mode { "Dark" } else { "Light" }));
}
