//! 可拖动的分隔条和自适应分栏。所有尺寸均为逻辑像素。

use gpui_kit::base::{ElementExt as _, FocusTrapElement as _, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme as _, Placement, h_flex,
    resizable::{ResizablePanel, ResizablePanelGroup, ResizableState, h_resizable, v_resizable},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::rc::Rc;

/// 带 Semi 边框的可拖动分栏。使用 Kit 原生面板的最小尺寸和拖动约束。
/// 请把分栏放进宽高确定的容器。提供 [`ResizableState`] 可在切页后保留尺寸。
#[derive(IntoElement)]
pub struct SemiGridSplitter(ResizablePanelGroup);

impl SemiGridSplitter {
    pub fn new(id: impl Into<ElementId>, axis: Axis) -> Self {
        Self(match axis {
            Axis::Horizontal => h_resizable(id),
            Axis::Vertical => v_resizable(id),
        })
    }

    pub fn with_state(self, state: &Entity<ResizableState>) -> Self {
        Self(self.0.with_state(state))
    }

    pub fn panel(self, panel: ResizablePanel) -> Self {
        Self(self.0.child(panel))
    }

    pub fn into_group(self) -> ResizablePanelGroup {
        self.0
    }
}

impl RenderOnce for SemiGridSplitter {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .child(self.into_group())
    }
}

/// 分栏展开时推开内容或覆盖内容。紧凑模式会在收起时显示宿主提供的窄栏。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitViewMode {
    Inline,
    Overlay,
    CompactInline,
    CompactOverlay,
    /// 根据分栏自身的可用宽度或高度切换紧凑内嵌和紧凑覆盖。
    Adaptive,
}

impl SplitViewMode {
    fn resolve(self, narrow: bool) -> Self {
        match self {
            Self::Adaptive if narrow => Self::CompactOverlay,
            Self::Adaptive => Self::CompactInline,
            mode => mode,
        }
    }
}

struct PaneState {
    narrow: bool,
    overlay: bool,
    focus: FocusHandle,
    previous: Option<WeakFocusHandle>,
}

type Dismiss = Rc<dyn Fn(&mut Window, &mut App)>;

/// 独立分栏或页面内抽屉。由宿主保存开关状态，遮罩和 Esc 通过 [`Self::on_dismiss`] 请求收起。
/// 使用 [`Self::compact_pane`] 提供窄栏内容。嵌套分栏时断点仍按本容器测量。
#[derive(IntoElement)]
pub struct SemiSplitView {
    id: ElementId,
    mode: SplitViewMode,
    placement: Placement,
    open: bool,
    extent: Pixels,
    compact_extent: Pixels,
    breakpoint: Pixels,
    pane: AnyElement,
    overlay_pane: Option<AnyElement>,
    compact: Option<AnyElement>,
    content: AnyElement,
    dismiss: Option<Dismiss>,
}

impl SemiSplitView {
    pub fn new(
        id: impl Into<ElementId>,
        pane: impl IntoElement,
        content: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            mode: SplitViewMode::Adaptive,
            placement: Placement::Left,
            open: true,
            extent: px(220.),
            compact_extent: px(52.),
            breakpoint: px(560.),
            pane: pane.into_any_element(),
            overlay_pane: None,
            compact: None,
            content: content.into_any_element(),
            dismiss: None,
        }
    }

    pub fn mode(mut self, mode: SplitViewMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn pane_size(mut self, extent: Pixels) -> Self {
        self.extent = extent.max(px(0.));
        self
    }

    pub fn compact_pane(mut self, extent: Pixels, content: impl IntoElement) -> Self {
        self.compact_extent = extent.max(px(0.));
        self.compact = Some(content.into_any_element());
        self
    }

    /// 按需为覆盖模式提供不同的操作，例如选中后自动收起。缺省时沿用普通面板。
    pub fn overlay_pane(mut self, pane: impl IntoElement) -> Self {
        self.overlay_pane = Some(pane.into_any_element());
        self
    }

    pub fn breakpoint(mut self, breakpoint: Pixels) -> Self {
        self.breakpoint = breakpoint.max(px(0.));
        self
    }

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.dismiss = Some(Rc::new(handler));
        self
    }
}

fn pane_frame(placement: Placement, extent: Pixels, cx: &App) -> Div {
    let base = div()
        .flex_none()
        .overflow_hidden()
        .bg(cx.theme().sidebar)
        .border_color(cx.theme().border);
    match placement {
        Placement::Left => base.w(extent).max_w_full().h_full().border_r_1(),
        Placement::Right => base.w(extent).max_w_full().h_full().border_l_1(),
        Placement::Top => base.h(extent).max_h_full().w_full().border_b_1(),
        Placement::Bottom => base.h(extent).max_h_full().w_full().border_t_1(),
    }
}

impl RenderOnce for SemiSplitView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state((self.id.clone(), "split-state"), cx, |_, cx| PaneState {
                narrow: false,
                overlay: false,
                focus: cx.focus_handle(),
                previous: None,
            });
        let mode = self.mode.resolve(state.read(cx).narrow);
        let overlay =
            self.open && matches!(mode, SplitViewMode::Overlay | SplitViewMode::CompactOverlay);
        let compact = matches!(
            mode,
            SplitViewMode::CompactInline | SplitViewMode::CompactOverlay
        );
        let placement = self.placement;
        let mut base = match placement {
            Placement::Left => h_flex(),
            Placement::Right => h_flex().flex_row_reverse(),
            Placement::Top => v_flex(),
            Placement::Bottom => v_flex().flex_col_reverse(),
        }
        .id(self.id)
        .size_full()
        .min_w_0()
        .min_h_0()
        .relative()
        .overflow_hidden()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().border);

        if self.mode == SplitViewMode::Adaptive {
            let state = state.clone();
            base = base.on_prepaint(move |bounds, window, cx| {
                let span = if placement.is_horizontal() {
                    bounds.size.width
                } else {
                    bounds.size.height
                };
                let narrow = span < self.breakpoint;
                if state.read(cx).narrow != narrow {
                    state.update(cx, |state, _| state.narrow = narrow);
                    window.defer(cx, move |_, cx| state.update(cx, |_, cx| cx.notify()));
                }
            });
        }

        let modal = overlay && self.dismiss.is_some();
        if state.read(cx).overlay != modal {
            state.update(cx, |state, cx| {
                state.overlay = modal;
                let target = if modal {
                    state.previous = window.focused(cx).map(|focus| focus.downgrade());
                    Some(state.focus.clone())
                } else if state.focus.contains_focused(window, cx) {
                    state
                        .previous
                        .take()
                        .and_then(|previous| previous.upgrade())
                } else {
                    None
                };
                if let Some(target) = target {
                    window.defer(cx, move |window, cx| target.focus(window, cx));
                }
            });
        }

        let body = div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .size_full()
            .overflow_hidden()
            .child(self.content);
        let pane = pane_frame(placement, self.extent, cx);
        if self.open && !overlay {
            return base.child(pane.child(self.pane)).child(body);
        }
        if compact && let Some(compact) = self.compact {
            // 覆盖展开时保留占位，避免正文跳动，窄栏自身不再参与交互。
            base = base.child(
                pane_frame(placement, self.compact_extent.min(self.extent), cx)
                    .when(!overlay, |rail| rail.child(compact)),
            );
        }
        base = base.child(body);
        if !overlay {
            return base;
        }

        let pane = match placement {
            Placement::Left | Placement::Top => pane.absolute().top_0().left_0(),
            Placement::Right => pane.absolute().top_0().right_0(),
            Placement::Bottom => pane.absolute().bottom_0().left_0(),
        }
        .child(self.overlay_pane.unwrap_or(self.pane))
        .occlude()
        .shadow_lg();
        let mut shade = div()
            .id("panel-shade")
            .test_support()
            .absolute()
            .inset_0()
            .occlude()
            .bg(cx.theme().overlay);
        if let Some(dismiss) = self.dismiss {
            let click = dismiss.clone();
            shade = shade.on_click(move |_, window, cx| {
                cx.stop_propagation();
                click(window, cx);
            });
            let pane = pane
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        cx.stop_propagation();
                        dismiss(window, cx);
                    }
                })
                .focus_trap("drawer-pane", &state.read(cx).focus);
            return base.child(shade).child(pane);
        }
        base.child(shade).child(pane)
    }
}
