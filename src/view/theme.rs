//! Theme color definitions for dark and light modes.

use eframe::egui;

/// Molokai theme colors (dark).
#[derive(Debug, Clone)]
pub struct MolokaiColors {
    pub bg: egui::Color32,
    pub panel_bg: egui::Color32,
    pub text: egui::Color32,
    pub text_dim: egui::Color32,
    pub accent: egui::Color32,
    pub accent_hover: egui::Color32,
    pub button_bg: egui::Color32,
    pub button_hover: egui::Color32,
    pub highlight: egui::Color32,
}

impl MolokaiColors {
    pub fn new() -> Self {
        Self {
            bg: egui::Color32::from_rgb(16, 16, 26),       // deep dark bg
            panel_bg: egui::Color32::from_rgb(24, 24, 38),  // slightly lighter panel
            text: egui::Color32::from_rgb(247, 247, 247),   // bright white text
            text_dim: egui::Color32::from_rgb(140, 140, 160), // muted text
            accent: egui::Color32::from_rgb(147, 127, 61),   // molokai yellow/gold
            accent_hover: egui::Color32::from_rgb(180, 155, 75),
            button_bg: egui::Color32::from_rgb(40, 40, 60),
            button_hover: egui::Color32::from_rgb(60, 60, 85),
            highlight: egui::Color32::from_rgb(60, 50, 80),   // subtle highlight
        }
    }
}

/// Solarized light theme colors.
/// Based on the Solarized light palette: warm cream background with deep blue text.
#[derive(Debug, Clone)]
pub struct SolarizedColors {
    pub bg: egui::Color32,
    pub panel_bg: egui::Color32,
    pub text: egui::Color32,
    pub text_dim: egui::Color32,
    pub accent: egui::Color32,
    pub button_bg: egui::Color32,
    pub border: egui::Color32,
}

impl SolarizedColors {
    pub fn new() -> Self {
        Self {
            // Solarized base3 (cream)
            bg: egui::Color32::from_rgb(253, 246, 227),
            // Solarized base2 (warm light panel)
            panel_bg: egui::Color32::from_rgb(249, 241, 219),
            // Solarized base01 (dark text)
            text: egui::Color32::from_rgb(65, 89, 107),
            // Solarized base0 (muted text)
            text_dim: egui::Color32::from_rgb(132, 151, 168),
            // Solarized blue for accents
            accent: egui::Color32::from_rgb(38, 139, 210),
            // Light button backgrounds (Solarized base2 with slight tint)
            button_bg: egui::Color32::from_rgb(235, 227, 200),
            // Subtle border color
            border: egui::Color32::from_rgb(180, 170, 145),
        }
    }
}
