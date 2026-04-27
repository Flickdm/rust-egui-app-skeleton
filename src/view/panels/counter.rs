use eframe::egui;

use crate::view::{ThemeMode, ViewEvent};
use crate::view::theme::{MolokaiColors, SolarizedColors};

/// Render the Counter page content.
pub(crate) fn render_counter(
    ui: &mut egui::Ui,
    model: &mut crate::model::Model,
    events: &mut Vec<ViewEvent>,
    text_input: &mut String,
    theme: ThemeMode,
) {
    let (button_bg, _button_hover) = match theme {
        ThemeMode::Dark => {
            let c = MolokaiColors::new();
            (c.button_bg, c.button_hover)
        }
        ThemeMode::Light => {
            let _c = SolarizedColors::new();
            (egui::Color32::from_rgb(225, 218, 195), egui::Color32::from_rgb(215, 208, 180))
        }
    };

    ui.heading("Counter");
    ui.separator();

    ui.horizontal(|ui| {
        ui.label("Value:");
        ui.label(egui::RichText::new(format!("{}", model.counter)).size(32.0).color(egui::Color32::BLUE));
    });

    ui.horizontal(|ui| {
        if ui.add(egui::Button::new("Increment +1").fill(button_bg).min_size(egui::vec2(120.0, 28.0))).clicked() {
            events.push(ViewEvent::Increment(1));
        }
        if ui.add(egui::Button::new("Decrement -1").fill(button_bg).min_size(egui::vec2(120.0, 28.0))).clicked() {
            events.push(ViewEvent::Increment(-1));
        }
        if ui.add(egui::Button::new("Reset").fill(button_bg).min_size(egui::vec2(120.0, 28.0))).clicked() {
            events.push(ViewEvent::ResetCounter);
        }
    });

    ui.separator();
    ui.heading("Text Input");
    // Use a framed text edit with a visible background color
    let text_edit_response = ui.add(
        egui::TextEdit::singleline(text_input)
            .frame(egui::Frame {
                fill: match theme {
                    ThemeMode::Dark => egui::Color32::from_rgb(40, 40, 40),
                    ThemeMode::Light => egui::Color32::from_rgb(240, 240, 240),
                },
                inner_margin: egui::Margin::same(4),
                ..Default::default()
            })
            .hint_text("Enter text...")
            .min_size(egui::vec2(300.0, 28.0)),
    );
    if text_edit_response.changed() && !text_input.is_empty() {
        events.push(ViewEvent::TextChanged(text_input.clone()));
    }
}
