//! 控件共享的交互颜色。渲染时从当前主题解析，切换模式后无需同步另一份调色板。

use gpui_kit::{Hsla, component::Theme};

/// 同一种填充在常态、悬停和按下时使用的背景色。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlColors {
    pub background: Hsla,
    pub hover: Hsla,
    pub active: Hsla,
}

impl ControlColors {
    /// 浅色按钮和填充式输入框共用的底色。
    pub fn filled(theme: &Theme) -> Self {
        Self {
            background: theme.secondary,
            hover: theme.secondary_hover,
            active: theme.secondary_active,
        }
    }

    /// 无边框和描边按钮共用的底色。
    pub fn borderless(theme: &Theme) -> Self {
        Self {
            background: theme.transparent,
            hover: theme.secondary,
            active: theme.secondary_hover,
        }
    }
}
