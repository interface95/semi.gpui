//! 控件共享的交互颜色。渲染时从当前主题解析，切换模式后无需同步另一份调色板。

use gpui_kit::{Hsla, component::Theme, hsla};

/// 标签、徽章和头像共用的颜色。按当前主题解析，让已选的颜色随主题切换。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SemanticColor {
    #[default]
    Neutral,
    Primary,
    Info,
    Success,
    Warning,
    Danger,
}

impl SemanticColor {
    /// 主题中的实色背景。
    pub fn color(self, theme: &Theme) -> Hsla {
        match self {
            Self::Neutral => theme.secondary,
            Self::Primary => theme.primary,
            Self::Info => theme.info,
            Self::Success => theme.success,
            Self::Warning => theme.warning,
            Self::Danger => theme.danger,
        }
    }

    /// 对应实色背景上的文字和图标色。
    pub fn foreground(self, theme: &Theme) -> Hsla {
        let preferred = match self {
            Self::Neutral => theme.secondary_foreground,
            Self::Primary => theme.primary_foreground,
            Self::Info => theme.info_foreground,
            Self::Success => theme.success_foreground,
            Self::Warning => theme.warning_foreground,
            Self::Danger => theme.danger_foreground,
        };
        // 小字优先使用实色对应的前景。部分亮色配白字过浅，先尝试主题正文色。
        let fill = self.color(theme);
        if contrast(preferred, fill) >= 4.5 {
            return preferred;
        }
        if contrast(theme.foreground, fill) >= 4.5 {
            return theme.foreground;
        }
        let black = hsla(0., 0., 0., 1.);
        if contrast(black, fill) >= 4.5 {
            black
        } else {
            hsla(0., 0., 1., 1.)
        }
    }

    /// 透明或浅色背景上的前景色，中性色使用正文色。
    pub fn text(self, theme: &Theme) -> Hsla {
        // 取同色系更深或更亮的一档，让小字在带底色的标签和徽章上仍然清晰。
        match (self, theme.is_dark()) {
            (Self::Neutral, _) => theme.foreground,
            (Self::Primary, false) => theme.primary_active,
            (Self::Info, false) => theme.info_active,
            (Self::Success, false) => theme.success_active,
            (Self::Warning, false) => theme.warning_active,
            (Self::Danger, false) => theme.danger_active,
            (Self::Primary, true) => theme.primary_hover,
            (Self::Info, true) => theme.info_hover,
            (Self::Success, true) => theme.success_hover,
            (Self::Warning, true) => theme.warning_hover,
            (Self::Danger, true) => theme.danger_hover,
        }
    }
}

// sRGB 相对亮度与前景、背景的对比度。
pub(super) fn contrast(fg: Hsla, bg: Hsla) -> f32 {
    let luminance = |color: Hsla| {
        let rgb = color.to_rgb();
        let [r, g, b] = [rgb.r, rgb.g, rgb.b].map(|v| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (a, b) = (luminance(fg), luminance(bg));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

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
