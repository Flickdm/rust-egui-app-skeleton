use eframe::egui;

use crate::view::{ThemeMode, ViewEvent};
use crate::view::theme::{MolokaiColors, SolarizedColors};

/// Render the top bar panel.
pub(crate) fn render_top_bar(
    ui: &mut egui::Ui,
    theme: ThemeMode,
    events: &mut Vec<ViewEvent>,
) {
    let (button_bg, _) = match theme {
        ThemeMode::Dark => {
            let c = MolokaiColors::new();
            (c.button_bg, c.text_dim)
        }
        ThemeMode::Light => {
            let c = SolarizedColors::new();
            (c.button_bg, c.text_dim)
        }
    };

    ui.horizontal_centered(|ui| {
        // App title
        ui.heading("egui App");

        // Theme toggle button
        let button_text = format!("{}", theme.icon());
        let button_size = egui::vec2(32.0, 32.0);

        // Spacer to push remaining items
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let response = ui.add_enabled(
                true,
                egui::Button::new(button_text)
                    .fill(button_bg)
                    .min_size(button_size),
            );

            if response.clicked() {
                events.push(ViewEvent::ToggleDarkMode);
            }
        });
    });
}
