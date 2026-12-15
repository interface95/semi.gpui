//! 轮播与圆点分页共用 `CarouselState`，支持键盘、拖动及循环导航。
//! 宿主负责将可见子项数量与状态的 item_count 保持一致。
use crate::{ButtonKind, SemiButton as _};
use gpui_kit::base::Button as Dot;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _,
    button::Button,
    carousel::{Carousel, CarouselContent, CarouselItem, CarouselState},
    h_flex, v_flex,
};
use gpui_kit::*;
use std::ops::Range;

fn page_window(selected: usize, count: usize, limit: usize) -> Range<usize> {
    let len = count.min(limit);
    let start = selected.saturating_sub(len / 2).min(count - len);
    start..start + len
}

/// 独立分页条。页数较多时只展示当前位置附近的圆点。
#[derive(IntoElement)]
pub struct SemiPipsPager {
    state: Entity<CarouselState>,
    limit: usize,
}
impl SemiPipsPager {
    pub fn new(state: &Entity<CarouselState>) -> Self {
        Self {
            state: state.clone(),
            limit: 7,
        }
    }
    pub fn visible_count(mut self, count: usize) -> Self {
        self.limit = count.max(1);
        self
    }
}
impl RenderOnce for SemiPipsPager {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state;
        let watched = state.clone();
        window.use_keyed_state(("semi-pager-state", state.entity_id()), cx, move |_, cx| {
            cx.observe(&watched, |_, _, cx| cx.notify())
        });
        let snapshot = state.read(cx);
        let count = snapshot.item_count();
        let selected = snapshot.selected_index().unwrap_or_default();
        let arrow = |next: bool| {
            let state = state.clone();
            let (id, label, icon, enabled) = if next {
                (
                    "pip-next",
                    "下一页",
                    IconName::ChevronRight,
                    snapshot.has_next(),
                )
            } else {
                (
                    "pip-prev",
                    "上一页",
                    IconName::ChevronLeft,
                    snapshot.has_previous(),
                )
            };
            Button::new(id)
                .small()
                .borderless(ButtonKind::Tertiary, cx)
                .icon(icon)
                .accessibility_label(label)
                .disabled(!enabled)
                .on_click(move |_, _, cx| {
                    state.update(cx, |s, cx| {
                        if next {
                            s.select_next(cx);
                        } else {
                            s.select_previous(cx);
                        }
                    })
                })
        };
        let dots = page_window(selected, count, self.limit).map(|i| {
            let active = i == selected;
            let state = state.clone();
            let theme = cx.theme();
            Dot::new(("pip", i))
                .aria_selected(active)
                .accessibility_label(format!("第 {} 页，共 {count} 页", i + 1))
                .w(px(24.))
                .h(px(28.))
                .justify_center()
                .items_center()
                .cursor_pointer()
                .rounded(theme.radius)
                .hover(|s| s.bg(theme.secondary_hover))
                .focus_visible(|s| s.bg(theme.secondary_active))
                .child(
                    div()
                        .rounded_full()
                        .h(px(7.))
                        .w(px(if active { 17. } else { 7. }))
                        .bg(if active {
                            theme.primary
                        } else {
                            theme.muted_foreground.opacity(0.45)
                        }),
                )
                .on_click(move |_, _, cx| {
                    state.update(cx, |s, cx| {
                        s.select_index(i, cx);
                    })
                })
        });
        h_flex()
            .id(("semi-pager", state.entity_id()))
            .role(Role::Group)
            .aria_label("分页")
            .items_center()
            .justify_center()
            .gap_1()
            .child(arrow(false))
            .children(dots)
            .child(arrow(true))
    }
}

/// 把任意内容放入 Kit 轮播轨道。每个子元素对应一页。
#[derive(IntoElement)]
pub struct SemiCarousel {
    id: ElementId,
    label: SharedString,
    state: Entity<CarouselState>,
    height: Pixels,
    children: Vec<AnyElement>,
}
impl SemiCarousel {
    pub fn new(id: impl Into<ElementId>, state: &Entity<CarouselState>) -> Self {
        Self {
            id: id.into(),
            label: "轮播".into(),
            state: state.clone(),
            height: px(200.),
            children: Vec::new(),
        }
    }
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}
impl ParentElement for SemiCarousel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}
impl RenderOnce for SemiCarousel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = &self.state;
        let items = self.children.into_iter().enumerate().map(|(i, child)| {
            CarouselItem::new(("slide", i), i, state)
                .h_full()
                .child(child)
        });
        v_flex()
            .w_full()
            .min_w_0()
            .gap_2()
            .child(
                Carousel::new(self.id, state)
                    .accessibility_label(self.label)
                    .w_full()
                    .h(self.height)
                    .rounded(cx.theme().radius_lg)
                    .child(CarouselContent::new(state).size_full().children(items)),
            )
            .child(SemiPipsPager::new(state))
    }
}

#[cfg(test)]
mod tests {
    use super::{CarouselState, SemiCarousel, page_window};
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{
        AppContext, Context, Entity, IntoElement, ParentElement, Render, TestAppContext, Window, px,
    };
    #[test]
    fn pager_shows_a_bounded_window() {
        assert_eq!(page_window(0, 0, 7), 0..0);
        assert_eq!(page_window(0, 2, 7), 0..2);
        assert_eq!(page_window(9, 10, 5), 5..10);
        assert_eq!(page_window(5, 10, 5), 3..8);
    }
    struct Deck(Entity<CarouselState>);
    impl Render for Deck {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            SemiCarousel::new("gallery", &self.0)
                .height(px(140.))
                .accessibility_label("通知")
                .children(["第一页", "第二页", "第三页"])
        }
    }
    #[gpui_kit::test]
    fn non_looping_pager_and_deck_share_the_current_page(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
        });
        let (_, screen) = cx.add_window_view(|_, cx| Deck(cx.new(|_| CarouselState::new(3))));
        screen.update(|w, cx| {
            w.render_frame(cx);
            assert_eq!(w.find("pip-prev").disabled(), Some(true));
            w.click("pip-next", cx);
            assert_eq!(w.find(("pip", 1usize)).selected(), Some(true));
            w.click(("pip", 2usize), cx);
            assert_eq!(w.find("pip-next").disabled(), Some(true));
            w.click("pip-prev", cx);
            assert_eq!(w.find(("pip", 1usize)).selected(), Some(true));
        });
    }
}
