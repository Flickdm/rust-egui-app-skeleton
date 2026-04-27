/// Application theme mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub(crate) fn icon(&self) -> &'static str {
        match self {
            ThemeMode::Dark => "\u{1F319}",  // moon
            ThemeMode::Light => "\u{2600}",   // sun
        }
    }
}
