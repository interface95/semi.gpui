//! 使用当前主题的进度指示和滑块。交互、键盘操作和无障碍语义由 GPUI Kit 提供。
//!
//! 使用同一个 `SliderState` 作为进度值来源。宿主订阅 `SliderEvent::Change` 并请求重绘。
//!
//! ```no_run
//! use gpui_kit::{App, Entity, IntoElement, ParentElement as _};
//! use gpui_kit::component::{slider::SliderState, v_flex};
//! use gpui_semi::{ProgressKind, ProgressLabel, SemiProgress, SemiSlider};
//!
//! fn preview(state: &Entity<SliderState>, cx: &App) -> impl IntoElement {
//!     v_flex()
//!         .child(SemiSlider::new(state).ticks(10).accessibility_label("调整进度"))
//!         .child(SemiProgress::new("download")
//!             .accessibility_label("下载进度")
//!             .kind(ProgressKind::Success)
//!             .label(ProgressLabel::Right)
//!             .value(state.read(cx).value().end()))
//! }
//! ```

use gpui_kit::base::LayoutDirection;
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, Theme, h_flex,
    progress::Progress,
    slider::{Slider, SliderState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

#[cfg(test)]
mod tests;

/// 进度条的语义色，每帧按当前主题解析。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProgressKind {
    #[default]
    Primary,
    Secondary,
    Tertiary,
    Success,
    Warning,
    Danger,
}

impl ProgressKind {
    /// 环形进度、图例等也可以使用相同的色值。
    pub fn color(self, theme: &Theme) -> Hsla {
        match self {
            Self::Primary => theme.primary,
            Self::Secondary => theme.info,
            Self::Tertiary => theme.muted_foreground,
            Self::Success => theme.success,
            Self::Warning => theme.warning,
            Self::Danger => theme.danger,
        }
    }
}

/// 百分比在水平进度条旁的位置。加载时隐藏百分比。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProgressLabel {
    #[default]
    Hidden,
    Left,
    Right,
}

/// 带可选百分比的细进度条。由外层容器决定可用宽度。
#[derive(IntoElement)]
pub struct SemiProgress {
    bar: Progress,
    kind: ProgressKind,
    label: ProgressLabel,
    value: f32,
    loading: bool,
}

impl SemiProgress {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            bar: Progress::new(id),
            kind: ProgressKind::default(),
            label: ProgressLabel::default(),
            value: 0.,
            loading: false,
        }
    }

    /// 百分比限制在 0 到 100 之间，非数字按零处理。
    pub fn value(mut self, percent: f32) -> Self {
        self.value = if percent.is_nan() {
            0.
        } else {
            percent.clamp(0., 100.)
        };
        self
    }

    pub fn kind(mut self, kind: ProgressKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn label(mut self, placement: ProgressLabel) -> Self {
        self.label = placement;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.bar = self.bar.accessibility_label(label);
        self
    }

    /// 切换为不确定进度，沿用宿主的减弱动态效果设置。
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
}

impl RenderOnce for SemiProgress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let bar = self
            .bar
            .value(self.value)
            .loading(self.loading)
            .color(self.kind.color(theme))
            .with_size(px(4.))
            .rounded(theme.radius);
        let text = || {
            div()
                .flex_none()
                .w(px(45.))
                .font_weight(FontWeight::BOLD)
                .text_color(theme.foreground)
                .child(format!("{:.0}%", self.value))
        };
        h_flex()
            .w_full()
            .gap_4()
            .when(!self.loading && self.label == ProgressLabel::Left, |row| {
                row.child(text())
            })
            .child(div().flex_1().min_w_0().child(bar))
            .when(!self.loading && self.label == ProgressLabel::Right, |row| {
                row.child(text().text_right())
            })
    }
}

/// 绑定原生滑块状态，支持视觉刻度、区间和纵向布局。拖动步长由 `SliderState::step` 控制。
/// 区间滑块用方向键调整上限，按住 Shift 再按方向键可调整下限。
#[derive(IntoElement)]
pub struct SemiSlider {
    state: Entity<SliderState>,
    label: Option<SharedString>,
    ticks: u8,
    vertical: bool,
    reverse: bool,
    disabled: bool,
}

impl SemiSlider {
    pub fn new(state: &Entity<SliderState>) -> Self {
        Self {
            state: state.clone(),
            label: None,
            ticks: 0,
            vertical: false,
            reverse: false,
            disabled: false,
        }
    }

    /// 以等距短线标出给定数量的区间。零表示隐藏刻度。
    pub fn ticks(mut self, intervals: u8) -> Self {
        self.ticks = intervals;
        self
    }

    /// 沿竖直方向布局，由外层容器指定高度。
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// 单值滑块从当前位置向最大值填充，数值和键盘方向保持不变。
    pub fn reverse(mut self) -> Self {
        self.reverse = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for SemiSlider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let bar = if self.disabled {
            theme.muted_foreground.opacity(0.45)
        } else {
            theme.primary
        };
        let thumb = if self.disabled {
            theme.secondary
        } else {
            theme.slider_thumb
        };
        let slider = Slider::new(&self.state)
            .when(self.reverse, |slider| slider.reverse())
            .when_some(self.label, |slider, label| {
                slider.accessibility_label(label)
            })
            .disabled(self.disabled)
            .bg(bar)
            .text_color(thumb)
            .flex_none()
            .rounded(theme.radius);
        let (container, slider) = if self.vertical {
            (h_flex().h_full(), slider.vertical().h_full().w_6())
        } else {
            (v_flex().w_full(), slider.h_6().w_full())
        };
        // GPUI Kit 已为上限处理无修饰键的方向键，这里只补下限操作。
        let container = container.when(
            !self.disabled && self.state.read(cx).value().is_range(),
            |container| {
                container.on_key_down(move |event, window, cx| {
                    if event.keystroke.modifiers != Modifiers::shift() {
                        return;
                    }
                    let step = self.state.read(cx).accessibility_step();
                    let rtl = !self.vertical && LayoutDirection::global(cx).is_rtl();
                    let delta = match event.keystroke.key.as_str() {
                        "left" if rtl => step,
                        "right" if rtl => -step,
                        "up" | "right" => step,
                        "down" | "left" => -step,
                        _ => return,
                    };
                    self.state
                        .update(cx, |state, cx| state.step_thumb(true, delta, window, cx));
                    cx.stop_propagation();
                })
            },
        );
        container.child(slider).when(self.ticks > 0, |container| {
            let ticks = if self.vertical {
                v_flex().h_full()
            } else {
                h_flex().w_full()
            };
            container.child(ticks.justify_between().children((0..=self.ticks).map(|_| {
                let tick = div().bg(theme.muted_foreground.opacity(0.45));
                if self.vertical {
                    tick.w_1().h(px(1.))
                } else {
                    tick.h_1().w(px(1.))
                }
            })))
        })
    }
}
