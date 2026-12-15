//! A small GPUI Kit theme pair. The host owns the app, windows and mode preference.
//!
//! ```no_run
//! use gpui_kit::{App, component::ActiveTheme as _};
//! use gpui_harbor_theme::{activate, register};
//!
//! // Call after gpui_kit::init and before opening the first window.
//! fn install(cx: &mut App) -> gpui_kit::Result<()> {
//!     register(cx)?;
//!     activate(cx.theme().mode, cx)?;
//!     Ok(())
//! }
//! ```

use gpui_kit::component::{
    ActiveTheme as _, Theme, ThemeMode, ThemeRegistry,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
};
use gpui_kit::{App, Styled as _};
use std::fmt;

pub const LIGHT: &str = "Harbor Light";
pub const DARK: &str = "Harbor Dark";

/// Add the embedded pair to the host registry without changing the active colors.
/// GPUI Kit 1.0.0 keeps existing entries with the same name.
pub fn register(cx: &mut App) -> gpui_kit::Result<()> {
    ThemeRegistry::global_mut(cx).load_themes_from_str(include_str!("../themes/harbor.json"))
}

#[derive(Debug)]
pub struct MissingTheme(pub &'static str);

impl fmt::Display for MissingTheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Missing theme or incorrect appearance for {}", self.0)
    }
}

impl std::error::Error for MissingTheme {}

/// Install both modes together. Each palette explicitly sets the same geometry fields.
pub fn activate(mode: ThemeMode, cx: &mut App) -> Result<(), MissingTheme> {
    let themes = ThemeRegistry::global(cx).themes();
    let resolve = |name: &'static str, expected| {
        themes
            .get(name)
            .filter(|config| config.mode == expected)
            .cloned()
            .ok_or(MissingTheme(name))
    };
    let light = resolve(LIGHT, ThemeMode::Light)?;
    let dark = resolve(DARK, ThemeMode::Dark)?;
    Theme::update(cx, |theme| {
        if mode.is_dark() {
            theme.light_theme = light;
            theme.apply_config(&dark);
        } else {
            theme.dark_theme = dark;
            theme.apply_config(&light);
        }
    });
    Ok(())
}

/// Style a host button at render time, keeping its ID, focus and callback.
pub fn quiet_action(button: Button, cx: &App) -> Button {
    let theme = cx.theme();
    button
        .custom(
            ButtonCustomVariant::new(cx)
                .foreground(theme.primary)
                .hover(theme.secondary_hover)
                .active(theme.secondary_active),
        )
        .bg(theme.secondary)
}

#[cfg(test)]
mod tests;
