//! 轮播内容、分页和页面容器各自保存当前位置。
use super::{Gallery, Page, demo_group};
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Icon, Sizable as _, StyledExt as _, carousel::CarouselState, h_flex, v_flex,
};
use gpui_kit::*;
use gpui_semi::{SemanticColor, SemiCarousel, SemiPipsPager, SemiTag};

pub(super) struct Slides {
    news: Entity<CarouselState>,
    pages: Entity<CarouselState>,
    pager: Entity<CarouselState>,
    _watch: Subscription,
}
impl Slides {
    pub(super) fn new(_: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let pager = cx.new(|_| CarouselState::new(18));
        let watch = cx.observe(&pager, |_, _, cx| cx.notify());
        Self {
            news: cx.new(|_| CarouselState::new(4).with_looping(true)),
            pages: cx.new(|_| CarouselState::new(3)),
            pager,
            _watch: watch,
        }
    }
}

impl Gallery {
    pub(super) fn render_slides(&self, cx: &Context<Self>) -> Div {
        let t = cx.theme();
        let slides = &self.slides;
        let body = match self.page {
            Page::PipsPager => {
                let active = slides.pager.read(cx).selected_index().unwrap_or_default() + 1;
                let summary = h_flex()
                    .gap_2()
                    .items_baseline()
                    .justify_center()
                    .child(
                        div()
                            .text_3xl()
                            .font_semibold()
                            .text_color(t.primary)
                            .child(active.to_string()),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(t.muted_foreground)
                            .child(" / 18 页"),
                    );
                demo_group(
                    "长列表分页",
                    v_flex()
                        .py_4()
                        .gap_5()
                        .items_center()
                        .child(summary)
                        .child(SemiPipsPager::new(&slides.pager).visible_count(7)),
                    cx,
                )
            }
            Page::CarouselPage => {
                let pages = [
                    (
                        IconName::Palette,
                        "选择配色",
                        "点击右上角切换 Semi 和 One 的亮暗主题。",
                    ),
                    (
                        IconName::Search,
                        "查找控件",
                        "按 ⌘ K 搜索名称，再按回车直达示例。",
                    ),
                    (
                        IconName::Table,
                        "试用表格",
                        "双击任意单元格编辑，使用 Tab 继续输入。",
                    ),
                ];
                demo_group(
                    "新手引导",
                    SemiCarousel::new("guide", &slides.pages)
                        .height(px(234.))
                        .accessibility_label("新手引导")
                        .children(pages.into_iter().enumerate().map(
                            |(i, (icon, title, description))| {
                                v_flex()
                                    .size_full()
                                    .p_6()
                                    .items_center()
                                    .justify_center()
                                    .gap_3()
                                    .rounded(t.radius_lg)
                                    .bg(t.secondary)
                                    .child(Icon::new(icon).with_size(px(34.)).text_color(t.primary))
                                    .child(div().text_lg().font_semibold().child(title))
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(t.muted_foreground)
                                            .child(description),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(t.muted_foreground)
                                            .child(format!("步骤 {} / 3", i + 1)),
                                    )
                            },
                        )),
                    cx,
                )
            }
            _ => {
                let news = [
                    (
                        "设计资源",
                        "春季配色手册",
                        IconName::SwatchBook,
                        t.primary,
                        SemanticColor::Primary,
                    ),
                    (
                        "开发指南",
                        "从数据到表格",
                        IconName::Table,
                        t.success,
                        SemanticColor::Success,
                    ),
                    (
                        "团队协作",
                        "共享设计规范",
                        IconName::Users,
                        t.warning,
                        SemanticColor::Warning,
                    ),
                    (
                        "交互设计",
                        "键盘导航实践",
                        IconName::Keyboard,
                        t.info,
                        SemanticColor::Info,
                    ),
                ];
                demo_group(
                    "循环轮播",
                    v_flex()
                        .gap_3()
                        .child(
                            SemiCarousel::new("news", &slides.news)
                                .height(px(208.))
                                .accessibility_label("推荐阅读")
                                .children(news.into_iter().enumerate().map(
                                    |(i, (category, title, icon, color, kind))| {
                                        h_flex()
                                            .size_full()
                                            .px_6()
                                            .gap_3()
                                            .rounded(t.radius_lg)
                                            .bg(color.opacity(0.1))
                                            .child(
                                                v_flex()
                                                    .flex_1()
                                                    .gap_3()
                                                    .items_start()
                                                    .child(SemiTag::new(category).color(kind))
                                                    .child(
                                                        div()
                                                            .text_xl()
                                                            .font_semibold()
                                                            .child(title),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(t.muted_foreground)
                                                            .child(format!("0{}   /   04", i + 1)),
                                                    ),
                                            )
                                            .child(
                                                Icon::new(icon)
                                                    .with_size(px(68.))
                                                    .text_color(color),
                                            )
                                    },
                                )),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(t.muted_foreground)
                                .child("点击圆点跳转，或聚焦轮播后按左右方向键切换。"),
                        ),
                    cx,
                )
            }
        };
        v_flex().w_full().child(body)
    }
}
