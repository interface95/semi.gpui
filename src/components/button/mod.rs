//! Semi 的按钮外观。
//!
//! [`ButtonKind`] 决定语义色，[`ButtonAppearance`] 决定底色、描边和交互状态。
//! 也可以通过 [`SemiButton`] 单独设置外观，沿用控件原本的内边距。

use crate::{
    styles::{EMPHASIS, control_height},
    theme::ControlColors,
};
use gpui_kit::component::button::{
    Button, ButtonCustomVariant, ButtonVariants as _, DropdownButton,
};
use gpui_kit::component::{
    ActiveTheme as _, Colorize as _, Disableable as _, Sizable as _, Size, Theme,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{App, BoxShadow, Hsla, Styled as _, px};

/// Semi 的按钮类型，决定按钮的语义色。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonKind {
    /// 主要：品牌蓝。
    #[default]
    Primary,
    /// 次要：浅蓝。
    Secondary,
    /// 第三：中性灰。
    Tertiary,
    /// 成功：绿色。Semi 的按钮没有这个类型，为了和组件库的语义色对齐而补上。
    Success,
    /// 警告：橙色。
    Warning,
    /// 危险：红色。
    Danger,
}

impl ButtonKind {
    fn text_color(self, theme: &Theme) -> Hsla {
        match self {
            Self::Primary => theme.primary,
            Self::Secondary => theme.info,
            Self::Tertiary => theme.foreground.opacity(0.8),
            Self::Success => theme.success,
            Self::Warning => theme.warning,
            Self::Danger => theme.danger,
        }
    }

    fn variant(self, colors: ControlColors, cx: &App) -> ButtonCustomVariant {
        ButtonCustomVariant::new(cx)
            .foreground(self.text_color(cx.theme()))
            .hover(colors.hover)
            .active(colors.active)
    }

    fn outline_color(self, theme: &Theme) -> Hsla {
        match self {
            Self::Success | Self::Warning | Self::Danger => self.text_color(theme),
            _ => theme.border,
        }
    }
}

/// Semi 标准按钮的外观。配合 [`ButtonKind`] 可在运行时切换同一组按钮的样式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonAppearance {
    /// 浅色填充。
    #[default]
    Light,
    /// 实色填充。
    Solid,
    /// 透明底，成功、警告、危险按钮的描边与文字同色。
    Outline,
    /// 无边框。
    Borderless,
}

impl ButtonAppearance {
    /// 给文字按钮应用标准间距和配色，保留调用方设置的高度。
    pub fn apply(self, button: Button, kind: ButtonKind, cx: &App) -> Button {
        self.apply_padded(button, kind, cx.theme().spacing_tokens().md, cx)
    }

    /// 文字按钮的三个标准高度分别为 24、32 和 40px。分割按钮的箭头继承同一高度。
    pub fn apply_sized(self, button: Button, kind: ButtonKind, size: Size, cx: &App) -> Button {
        let padding = match size {
            Size::XSmall => px(4.),
            Size::Small => px(6.),
            Size::Large => px(16.),
            _ => cx.theme().spacing_tokens().md,
        };
        // Kit 的 Large 和 Medium 共用 32px，箭头只读取按钮尺寸，不读取显式高度。
        let height = control_height(size);
        let size = if size == Size::Large {
            Size::Size(height)
        } else {
            size
        };
        let button = button.with_size(size).h(height);
        self.apply_padded(button, kind, padding, cx)
    }

    fn apply_padded(
        self,
        button: Button,
        kind: ButtonKind,
        padding: gpui_kit::Pixels,
        cx: &App,
    ) -> Button {
        match self {
            Self::Light => button.light(kind, cx).px(padding),
            Self::Solid => button.solid(kind, cx).px(padding),
            Self::Borderless => button.borderless(kind, cx).px(padding),
            Self::Outline => button.outlined(kind, cx).px(padding - px(1.)),
        }
    }

    /// 方形图标按钮。由调用方设置图标和无障碍名称。
    pub fn apply_icon(self, button: Button, kind: ButtonKind, size: Size, cx: &App) -> Button {
        // 只改变点击区域，避免 Kit 将自定义高度的 75% 当成图标尺寸。
        self.apply(button.with_size(Size::Medium), kind, cx)
            .size(control_height(size))
            .px_0()
    }

    /// 应用标准外观并禁用按钮，实色按钮使用中性填充。
    pub fn apply_disabled(self, button: Button, kind: ButtonKind, cx: &App) -> Button {
        self.apply(button, kind, cx)
            .disabled(true)
            .text_color(cx.theme().muted_foreground)
            .when(self == Self::Outline, |button| {
                button.border_color(cx.theme().border)
            })
            .when(self == Self::Solid, |button| {
                button.bg(ControlColors::filled(cx.theme()).background)
            })
    }

    /// 给分割按钮的外层和箭头配色。主按钮使用同一外观的 [`Self::apply`]。
    pub fn apply_split(self, split: DropdownButton, kind: ButtonKind, cx: &App) -> DropdownButton {
        let theme = cx.theme();
        // 箭头继承自定义变体，但不会继承主按钮单独指定的背景。
        let fill = match (self, kind) {
            (Self::Light, _) => ControlColors::filled(theme).background,
            (Self::Solid, ButtonKind::Tertiary) => theme.muted_foreground,
            _ => theme.transparent,
        };
        split
            .rounded(theme.radius)
            .bg(fill)
            .when(self == Self::Outline, |split| {
                // Kit 的 outline 会把箭头染色并冲淡边框。两侧共享透明底和一圈不占布局的内描边。
                let ink = theme.foreground;
                let variant = ButtonCustomVariant::new(cx)
                    .foreground(kind.text_color(theme))
                    .hover(ink.opacity(if theme.is_dark() { 0.12 } else { 0.05 }))
                    .active(ink.opacity(if theme.is_dark() { 0.16 } else { 0.08 }));
                split.custom(variant).shadow(vec![
                    BoxShadow::new(px(0.), px(0.), kind.outline_color(theme))
                        .spread_radius(px(1.))
                        .inset(),
                ])
            })
    }
}

/// 给组件库的 `Button` 加上 Semi 的四种按钮主题，并统一成 Semi 的半粗字重。
///
/// ```no_run
/// use gpui_kit::component::button::Button;
/// use gpui_kit::*;
/// use gpui_semi::{ButtonKind, SemiButton as _};
///
/// fn actions(cx: &App) -> impl IntoElement {
///     div()
///         .child(Button::new("save").solid(ButtonKind::Primary, cx).label("保存"))
///         .child(Button::new("delete").light(ButtonKind::Danger, cx).label("删除"))
/// }
/// ```
pub trait SemiButton: Sized {
    /// 浅色按钮：浅灰底、语义色文字、没有描边。这是 Semi 的默认按钮主题。
    fn light(self, kind: ButtonKind, cx: &App) -> Self;

    /// 实色按钮：语义色做底，用于页面上最主要的操作。
    ///
    /// 需要禁用态的中性填充时使用 [`ButtonAppearance::apply_disabled`]。
    fn solid(self, kind: ButtonKind, cx: &App) -> Self;

    /// 无边框按钮：常态只有语义色文字，悬停时才出现浅灰底。
    fn borderless(self, kind: ButtonKind, cx: &App) -> Self;

    /// 描边按钮：透明底加一圈浅色描边，文字用语义色。
    fn outlined(self, kind: ButtonKind, cx: &App) -> Self;
}

impl SemiButton for Button {
    fn light(self, kind: ButtonKind, cx: &App) -> Self {
        let colors = ControlColors::filled(cx.theme());
        // 自定义变体会降低基色的不透明度，常态底色要单独指定。
        self.custom(kind.variant(colors, cx))
            .bg(colors.background)
            .font_weight(EMPHASIS)
    }

    fn solid(self, kind: ButtonKind, cx: &App) -> Self {
        // 除了第三按钮，实色都交给组件库自带的变体，它们的配色已由主题换成 Semi 的。
        let button = match kind {
            ButtonKind::Primary => self.primary(),
            ButtonKind::Secondary => self.info(),
            ButtonKind::Success => self.success(),
            ButtonKind::Warning => self.warning(),
            ButtonKind::Danger => self.danger(),
            ButtonKind::Tertiary => {
                let theme = cx.theme();
                let base = theme.muted_foreground;

                // 往文字色靠一点：亮色下变深，暗色下变亮，和其他实色按钮的悬停方向一致。
                self.custom(
                    ButtonCustomVariant::new(cx)
                        .foreground(theme.background)
                        .hover(base.mix_oklab(theme.foreground, 0.85))
                        .active(base.mix_oklab(theme.foreground, 0.7)),
                )
                .bg(base)
                // Kit 的禁用前景也来自 muted_foreground，直接 disabled 时避免同色。
                .text_color(theme.background)
            }
        };

        button.font_weight(EMPHASIS)
    }

    fn borderless(self, kind: ButtonKind, cx: &App) -> Self {
        self.custom(kind.variant(ControlColors::borderless(cx.theme()), cx))
            .font_weight(EMPHASIS)
    }

    fn outlined(self, kind: ButtonKind, cx: &App) -> Self {
        let theme = cx.theme();
        let border = kind.outline_color(theme);
        // Kit 从变体读取悬停和按下态的边框，常态和交互态必须使用同一语义色。
        self.custom(
            kind.variant(ControlColors::borderless(theme), cx)
                .color(border),
        )
        .bg(theme.transparent)
        // 分割按钮的主操作与外框重合，先按主题底色合成，避免半透明描边叠深。
        .border_color(if border.a == 0. {
            border
        } else {
            theme.background.blend(border)
        })
        .border_1()
        .font_weight(EMPHASIS)
    }
}

#[cfg(test)]
mod tests;
