/// Events produced by the View that the Controller handles.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ViewEvent {
    /// Navigate to the given page.
    Navigate(crate::model::Page),
    /// Increment the counter by the given amount.
    Increment(i32),
    /// Reset the counter to zero.
    ResetCounter,
    /// Update the text input value.
    TextChanged(String),
    /// Toggle dark mode.
    ToggleDarkMode,
}
