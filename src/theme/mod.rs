//! 在 GPUI Kit 的注册表中管理亮暗主题。注册和应用分开，宿主可以自己决定启用时间。

mod colors;
#[cfg(test)]
mod tests;
mod tokens;

use std::fmt;

use gpui_kit::App;
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode, ThemeRegistry};

pub use colors::{ControlColors, SemanticColor};

const SEMI_THEMES: &str = include_str!("../../themes/semi.json");
const CONTRAST_THEMES: &str = include_str!("../../themes/contrast.json");
// 从 Zed One 的界面配色映射而来。主题来源和 MIT 许可随配色文件一起分发。
const ONE_THEMES: &str = include_str!("../../themes/one/one.json");

/// 亮色主题在 `ThemeRegistry` 里的名字。
pub const LIGHT: &str = "Semi Light";

/// 暗色主题在 `ThemeRegistry` 里的名字。
pub const DARK: &str = "Semi Dark";

/// Zed One 的亮色配色，保留 Semi 的控件尺寸。
pub const ONE_LIGHT: &str = "One Light";

/// Zed One 的暗色配色。
pub const ONE_DARK: &str = "One Dark";
/// 高对比度亮色与暗色主题的注册名。
pub const CONTRAST_LIGHT: &str = "Contrast Light";
pub const CONTRAST_DARK: &str = "Contrast Dark";

/// 注册并启用 Semi，保留宿主当前的明暗模式。须在 `gpui_kit::init` 之后调用。
///
/// # Panics
///
/// 内嵌主题损坏或注册表中同名主题的明暗模式不匹配时会 panic。
pub fn init(cx: &mut App) {
    register(cx);
    apply(LIGHT, DARK, cx).expect("Semi 的亮暗主题应当可用");
}

/// 注册 Semi、Zed One 和高对比度主题，保留当前配色和注册表中已有的同名主题。
///
/// # Panics
///
/// 内嵌的主题文件无法解析时会 panic。
pub fn register(cx: &mut App) {
    let registry = ThemeRegistry::global_mut(cx);
    for source in [SEMI_THEMES, ONE_THEMES, CONTRAST_THEMES] {
        registry
            .load_themes_from_str(source)
            .expect("内嵌主题应当能解析");
    }
}

/// 解析独立的主题快照。宿主可将返回值传给局部渲染函数，不改变窗口或其他控件的全局主题。
/// 仍然读取 `cx.theme()` 的 Kit 子控件会继续使用全局主题。
pub fn preview(name: &str, cx: &App) -> Option<Theme> {
    let config = ThemeRegistry::global(cx).themes().get(name)?;
    let mut local = cx.theme().clone();
    local.apply_config(config);
    Some(local)
}

/// 没有找到与指定名称和明暗模式同时匹配的主题。
#[derive(Debug, PartialEq, Eq)]
pub struct ThemeNotFound {
    pub name: String,
    pub mode: ThemeMode,
}

impl fmt::Display for ThemeNotFound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mode = if self.mode.is_dark() {
            "暗色"
        } else {
            "亮色"
        };
        write!(f, "未注册名为「{}」的{mode}主题", self.name)
    }
}

impl std::error::Error for ThemeNotFound {}

/// 从注册表选用一对主题，保留当前明暗模式。之后调用 [`toggle_mode`] 将在这对主题间切换。
/// 两个名称和模式均匹配后才会更新窗口，任何一项缺失都保留原主题。
pub fn apply(light: &str, dark: &str, cx: &mut App) -> Result<(), ThemeNotFound> {
    apply_with_mode(light, dark, cx.theme().mode, cx)
}

/// 在一次窗口更新中同时应用指定主题对和明暗模式。
pub fn apply_with_mode(
    light: &str,
    dark: &str,
    mode: ThemeMode,
    cx: &mut App,
) -> Result<(), ThemeNotFound> {
    let themes = ThemeRegistry::global(cx).themes();
    let resolve = |name: &str, mode| {
        themes
            .get(name)
            .filter(|config| config.mode == mode)
            .cloned()
            .ok_or_else(|| ThemeNotFound {
                name: name.to_owned(),
                mode,
            })
    };
    let mut light = resolve(light, ThemeMode::Light)?;
    let mut dark = resolve(dark, ThemeMode::Dark)?;
    tokens::complete_pair(&mut light, &mut dark, cx.theme());

    // 只解析选定模式。另一套主题的可选字体和圆角不应提前影响当前窗口。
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

/// 在当前主题对的亮色和暗色之间切换。
pub fn toggle_mode(cx: &mut App) {
    let next = if cx.theme().is_dark() {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    };
    Theme::change(next, None, cx);
}
