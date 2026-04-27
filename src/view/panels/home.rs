use eframe::egui;

/// Render the Home page content.
pub(crate) fn render_home(ui: &mut egui::Ui) {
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
