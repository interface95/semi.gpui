//! Semi 滑动开关。轨道和滑块按独立尺寸绘制，键盘、焦点和无障碍语义交给 GPUI Base。

use gpui_kit::base::{
    LayoutDirection, LogicalStyledExt as _, Switch, SwitchThumb, SwitchTrack, spring,
};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, ThemeStyled as _,
    spinner::Spinner,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// 对应 Semi.Avalonia 的三档轨道与滑块尺寸。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ToggleSize {
    fn dimensions(self) -> (Pixels, Pixels, Pixels) {
        match self {
            Self::Small => (px(26.), px(16.), px(12.)),
            Self::Medium => (px(40.), px(24.), px(18.)),
            Self::Large => (px(54.), px(32.), px(24.)),
        }
    }
}

/// 受控的开关。宿主在 [`Self::on_change`] 中保存新值并通知视图重绘。
/// 未显示文字时，用 [`Self::accessibility_label`] 提供固定名称。
#[derive(IntoElement)]
pub struct ToggleSwitch {
    id: ElementId,
    control: Switch,
    checked: bool,
    disabled: bool,
    loading: bool,
    accent: bool,
    size: ToggleSize,
    label: Option<SharedString>,
    accessible_name: Option<SharedString>,
    symbols: Option<(char, char)>,
}

impl ToggleSwitch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            control: Switch::new(id.clone()),
            id,
            checked: false,
            disabled: false,
            loading: false,
            accent: false,
            size: ToggleSize::Medium,
            label: None,
            accessible_name: None,
            symbols: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn size(mut self, size: ToggleSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 加载时用旋转指示器替换滑块并暂停交互。
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// 关闭时使用危险色，开启时仍使用成功色。
    pub fn accent(mut self, accent: bool) -> Self {
        self.accent = accent;
        self
    }

    /// 轨道内的单字符关、开标记。小尺寸为滑块留出空间，隐藏标记。
    pub fn symbols(mut self, off: char, on: char) -> Self {
        self.symbols = Some((off, on));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible_name = Some(label.into());
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.control = self.control.on_change(move |next, _, window, cx| {
            handler(&next, window, cx);
        });
        self
    }
}

impl RenderOnce for ToggleSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let (width, height, knob) = self.size.dimensions();
        // 绝对定位以描边内侧为原点。停用的关闭态多一圈 1px 描边。
        let border = px(if self.disabled && !self.checked {
            1.
        } else {
            0.
        });
        let inset = (height - knob) / 2. - border;
        let blocked = self.disabled || self.loading;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let to_right = self.checked != rtl;
        let offset = spring(
            (self.id.clone(), "toggle-thumb"),
            if to_right { width - height } else { px(0.) },
            cx.theme().motion_tokens().spring_move.with_travel(!blocked),
            window,
            cx,
        );
        let theme = cx.theme();
        let thumb_color =
            if !self.checked && theme.is_dark() && theme.switch_thumb == theme.background {
                // 高对比度暗色中，亮色轨道上的黑色滑块在关闭后会与黑底重合。
                theme.foreground
            } else {
                theme.switch_thumb
            };
        let (fill, hover, pressed, foreground) = if self.checked {
            (
                theme.success,
                theme.success_hover,
                theme.success_active,
                theme.success_foreground,
            )
        } else if self.accent {
            (
                theme.danger,
                theme.danger_hover,
                theme.danger_active,
                theme.danger_foreground,
            )
        } else {
            (
                theme.secondary,
                theme.secondary_hover,
                theme.secondary_active,
                theme.muted_foreground,
            )
        };
        let indicator = SwitchThumb::new(self.checked)
            .absolute()
            .left(inset + offset)
            .top(inset)
            .size(knob)
            .rounded_full()
            .when(!self.loading, |thumb| thumb.bg(thumb_color).shadow_sm())
            .when(self.loading, |thumb| {
                if cx.reduce_motion() {
                    thumb.child(
                        Icon::new(IconName::Loader)
                            .with_size(knob)
                            .text_color(foreground),
                    )
                } else {
                    thumb.child(Spinner::new().with_size(knob).color(foreground))
                }
            });
        let track = SwitchTrack::new((self.id, "toggle-track"))
            .relative()
            .flex_shrink_0()
            .w(width)
            .h(height)
            .rounded_full()
            .bg(if self.loading { hover } else { fill })
            .when(self.disabled, |track| {
                if self.checked {
                    track.bg(fill.opacity(0.4))
                } else {
                    let background = if self.accent {
                        theme
                            .danger
                            .opacity(if theme.is_dark() { 0.2 } else { 0.08 })
                    } else {
                        theme.transparent
                    };
                    track
                        .bg(background)
                        .border_1()
                        .border_color(theme.secondary_hover)
                }
            })
            .when(!blocked, |track| {
                track
                    .group_hover("semi-toggle", |style| style.bg(hover))
                    .group_active("semi-toggle", |style| style.bg(pressed))
            })
            .when(
                focus.is_focused(window) && window.last_input_was_keyboard(),
                |track| track.focus_ring_style(window, cx),
            )
            .when_some(
                self.symbols.filter(|_| self.size != ToggleSize::Small),
                |track, (off, on)| {
                    let glyph = if self.checked { on } else { off };
                    track.child(
                        div()
                            .absolute()
                            .top(-border)
                            .left(if to_right { px(0.) } else { width / 2. } - border)
                            .w(width / 2.)
                            .h(height)
                            .flex()
                            .justify_center()
                            .items_center()
                            .text_size(if self.size == ToggleSize::Large {
                                px(14.)
                            } else {
                                px(12.)
                            })
                            .text_color(foreground)
                            .child(glyph.to_string()),
                    )
                },
            )
            .child(indicator);
        let name = self.accessible_name.or_else(|| self.label.clone());
        self.control
            .when_some(name, |control, name| control.accessibility_label(name))
            .track_focus(&focus)
            .checked(self.checked)
            .disabled(blocked)
            .group("semi-toggle")
            .h_flex()
            .flex_row_dir(cx)
            .items_center()
            .gap_2()
            .when(!blocked, |control| control.cursor_pointer())
            .when(blocked, |control| {
                control
                    .cursor_not_allowed()
                    .text_color(theme.muted_foreground)
            })
            .child(track)
            .when_some(self.label, |control, label| control.child(label))
    }
}

#[cfg(test)]
mod tests;
