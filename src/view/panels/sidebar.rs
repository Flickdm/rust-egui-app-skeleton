use eframe::egui;

use crate::view::{ThemeMode, ViewEvent};
use crate::view::menu::MenuItem;
use crate::view::theme::{MolokaiColors, SolarizedColors};

/// Render the sidebar panel.
pub(crate) fn render_sidebar(
    ui: &mut egui::Ui,
    theme: ThemeMode,
    model: &mut crate::model::Model,
    events: &mut Vec<ViewEvent>,
) {
    // Set sidebar background to match theme
    let panel_bg = match theme {
        ThemeMode::Dark => MolokaiColors::new().panel_bg,
        ThemeMode::Light => SolarizedColors::new().bg,
    };
    let (button_bg, text_dim, widget_bg) = match theme {
        ThemeMode::Dark => {
            let c = MolokaiColors::new();
            (c.button_bg, c.text_dim, c.panel_bg)
        }
        ThemeMode::Light => {
            let c = SolarizedColors::new();
            (egui::Color32::from_rgb(225, 218, 195), c.text_dim, egui::Color32::from_rgb(225, 218, 195))
        }
    };

    ui.visuals_mut().panel_fill = panel_bg;

    ui.vertical(|ui| {
        // For each menu item, render a button and check if it's active
        for item in MenuItem::ALL {
            let is_active = model.active_page == item.page;
            let response = ui.add(
                egui::Button::new(format!("{} {}", item.icon, item.label))
                    .fill(if is_active { widget_bg } else { button_bg })
                    .min_size(egui::vec2(0.0, 28.0)),
            );
            if response.clicked() {
                events.push(ViewEvent::Navigate(item.page));
            }
        }

        ui.separator();
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.label(egui::RichText::new("v0.1.0").color(text_dim).size(12.0));
        });
    });
}
