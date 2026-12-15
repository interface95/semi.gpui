//! 在滚动内容顶部继续向下拉可触发一次刷新。宿主订阅事件，在异步操作结束后调用 finish。
use gpui_kit::{
    base::TestSupportExt as _,
    component::{ActiveTheme as _, v_flex},
    *,
};
use std::time::{Duration, Instant};

/// 宿主可从工具栏、快捷键或下拉手势发起相同的请求。
#[derive(Clone, Copy, Debug)]
pub struct RefreshRequested;

#[derive(Default)]
pub struct RefreshState {
    busy: bool,
    scroll: ScrollHandle,
    drag: Pixels,
    previous: Option<Instant>,
}

impl EventEmitter<RefreshRequested> for RefreshState {}

impl RefreshState {
    pub fn is_refreshing(&self) -> bool {
        self.busy
    }

    /// 已有请求进行中时不会重复发出事件。
    pub fn request(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.drag = px(0.);
        self.previous = None;
        cx.emit(RefreshRequested);
        cx.notify();
    }

    pub fn finish(&mut self, cx: &mut Context<Self>) {
        self.busy = false;
        cx.notify();
    }

    fn pull(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        let delta = event.delta.pixel_delta(px(18.));
        let now = Instant::now();
        if self.busy
            || self.scroll.offset().y < px(0.)
            || delta.y <= delta.x.abs()
            || matches!(event.touch_phase, TouchPhase::Cancelled | TouchPhase::Ended)
        {
            self.drag = px(0.);
            self.previous = None;
            return;
        }
        if event.touch_phase == TouchPhase::Started
            || self
                .previous
                .is_none_or(|previous| now.duration_since(previous) > Duration::from_millis(300))
        {
            self.drag = px(0.);
        }
        self.previous = Some(now);
        self.drag += delta.y;
        if self.drag >= px(64.) {
            self.request(cx);
        }
        cx.stop_propagation();
    }
}

/// 放在有固定高度的容器中。内容过长时容器自动滚动。
#[derive(IntoElement)]
pub struct SemiRefreshContainer {
    id: ElementId,
    state: Entity<RefreshState>,
    content: Div,
}

impl SemiRefreshContainer {
    pub fn new(id: impl Into<ElementId>, state: &Entity<RefreshState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            content: v_flex().w_full().min_h_full().flex_none(),
        }
    }
}

impl ParentElement for SemiRefreshContainer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for SemiRefreshContainer {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let scroll = state.scroll.clone();
        div()
            .id(self.id)
            .test_support()
            .size_full()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .child(self.content.on_scroll(move |event, _, cx| {
                self.state.update(cx, |state, cx| state.pull(event, cx));
            }))
    }
}
