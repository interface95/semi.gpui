//! 分隔条复用原生缩放约束。分栏和页面抽屉共享侧栏内容，状态独立。
use super::*;
use gpui_kit::component::{Placement, resizable::resizable_panel};
use gpui_semi::{SemiGridSplitter, SemiSplitView, SplitViewMode};

const FILES: [&str; 3] = ["图标清单", "排版规范", "设计色板"];

const DRAWER_MODES: [(SplitViewMode, &str); 4] = [
    (SplitViewMode::Overlay, "覆盖"),
    (SplitViewMode::Inline, "并排"),
    (SplitViewMode::CompactOverlay, "紧凑覆盖"),
    (SplitViewMode::CompactInline, "紧凑并排"),
];

const DESTINATIONS: [(&str, IconName, [&str; 3]); 3] = [
    (
        "收件箱",
        IconName::Inbox,
        ["设计评审邀请", "本周开发进展", "图标库更新"],
    ),
    (
        "稍后读",
        IconName::Clock,
        ["季度报告", "配色指南", "组件命名约定"],
    ),
    (
        "收藏",
        IconName::Star,
        ["交互草图", "项目时间表", "快捷键清单"],
    ),
];

#[derive(Default)]
pub(super) struct Pane {
    open: bool,
    mode: usize,
    right: bool,
    active: usize,
}

impl Gallery {
    pub(super) fn grid_splitter(&self, cx: &Context<Self>) -> Div {
        let vertical = self.layout.vertical;
        let axis = if vertical {
            Axis::Vertical
        } else {
            Axis::Horizontal
        };
        let initial = px(if vertical { 112. } else { 174. });
        let state = &self.layout.sizes[usize::from(vertical)];
        let controls = h_flex()
            .gap_2()
            .flex_wrap()
            .child(
                Button::new("splitter-axis")
                    .light(ButtonKind::Primary, cx)
                    .icon(if vertical {
                        IconName::Columns2
                    } else {
                        IconName::Rows2
                    })
                    .label(if vertical {
                        "左右分栏"
                    } else {
                        "上下分栏"
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.layout.vertical = !this.layout.vertical;
                        cx.notify();
                    })),
            )
            .children(
                [
                    ("splitter-smaller", "缩小", -24.),
                    ("splitter-larger", "放大", 24.),
                    ("splitter-reset", "重置", 0.),
                ]
                .map(|(id, label, delta)| {
                    let state = state.clone();
                    Button::new(id)
                        .light(ButtonKind::Tertiary, cx)
                        .label(label)
                        .on_click(move |_, window, cx| {
                            state.update(cx, |state, cx| {
                                let size = if delta == 0. {
                                    initial
                                } else {
                                    state.sizes().first().copied().unwrap_or(initial) + px(delta)
                                };
                                state.resize_panel(0, size, window, cx);
                            });
                        })
                }),
            );
        let selected = self.layout.preview;
        let files = v_flex()
            .id("files-pane")
            .test_support()
            .role(Role::Group)
            .aria_label("文件列表")
            .size_full()
            .min_w_0()
            .overflow_hidden()
            .bg(cx.theme().secondary)
            .p_2()
            .gap_2()
            .child(
                div()
                    .px_2()
                    .pt_1()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child("设计资源"),
            )
            .child(
                (if vertical { h_flex() } else { v_flex() })
                    .gap_1()
                    .children(FILES.into_iter().enumerate().map(|(index, label)| {
                        let active = index == selected;
                        Button::new(("preview-file", index))
                            .when(active, |button| {
                                button
                                    .light(ButtonKind::Primary, cx)
                                    .bg(cx.theme().background)
                            })
                            .when(!active, |button| {
                                button.borderless(ButtonKind::Tertiary, cx)
                            })
                            .when(!vertical, |button| button.w_full().justify_start())
                            .aria_selected(active)
                            .label(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.layout.preview = index;
                                cx.notify();
                            }))
                    })),
            );
        let preview = match selected {
            0 => h_flex().gap_2().flex_wrap().children(
                [
                    IconName::Layers,
                    IconName::Folder,
                    IconName::Clock,
                    IconName::Inbox,
                    IconName::Star,
                    IconName::Heart,
                ]
                .map(|icon| {
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(34.))
                        .rounded(cx.theme().radius)
                        .bg(cx.theme().secondary)
                        .child(Icon::new(icon).text_color(cx.theme().primary))
                }),
            ),
            1 => h_flex()
                .gap_3()
                .flex_wrap()
                .child(div().text_lg().font_semibold().child("标题"))
                .child("正文")
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child("说明"),
                ),
            _ => h_flex().gap_2().flex_wrap().children(
                [
                    cx.theme().primary,
                    cx.theme().info,
                    cx.theme().success,
                    cx.theme().warning,
                    cx.theme().danger,
                ]
                .map(|color| div().size(px(32.)).rounded(cx.theme().radius).bg(color)),
            ),
        };
        let editor = v_flex()
            .id("editor-pane")
            .test_support()
            .role(Role::Group)
            .aria_label(FILES[selected])
            .size_full()
            .overflow_hidden()
            .p_3()
            .gap_3()
            .child(div().font_semibold().child(FILES[selected]))
            .child(preview);
        let split = SemiGridSplitter::new(("layout-splitter", usize::from(vertical)), axis)
            .with_state(state)
            .panel(
                resizable_panel()
                    .size(initial)
                    .size_range(px(100.)..px(320.))
                    .fixed()
                    .child(files),
            )
            .panel(
                resizable_panel()
                    .size_range(px(105.)..Pixels::MAX)
                    .child(editor),
            );
        v_flex()
            .w_full()
            .gap_3()
            .p_2()
            .child(controls)
            .child(div().h(px(274.)).w_full().child(split))
            .child(muted(
                "拖动分隔条调整文件区大小。两个方向分别保留上一次设置。",
                cx,
            ))
    }

    pub(super) fn pane_page(&self, drawer: bool, cx: &Context<Self>) -> Div {
        let state = &self.layout.panes[usize::from(drawer)];
        let mode = if drawer {
            DRAWER_MODES[state.mode].0
        } else {
            SplitViewMode::Adaptive
        };
        let mode_controls =
            h_flex()
                .flex_wrap()
                .gap_2()
                .children(DRAWER_MODES.iter().enumerate().map(|(i, &(_, name))| {
                    let selected = i == state.mode;
                    Button::new(("drawer-mode", i))
                        .small()
                        .when(selected, |button| button.solid(ButtonKind::Primary, cx))
                        .when(!selected, |button| button.light(ButtonKind::Tertiary, cx))
                        .aria_selected(selected)
                        .label(name)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.layout.panes[1].mode = i;
                            cx.notify();
                        }))
                }));
        let (title, _, rows) = DESTINATIONS[state.active];
        let placement = if state.right {
            Placement::Right
        } else {
            Placement::Left
        };
        let primary = h_flex()
            .w_full()
            .gap_3()
            .child(
                Button::new(if drawer {
                    "drawer-toggle"
                } else {
                    "split-toggle"
                })
                .light(ButtonKind::Primary, cx)
                .icon(IconName::PanelLeft)
                .aria_expanded(state.open)
                .label(if state.open {
                    "收起导航"
                } else {
                    "展开导航"
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    let state = &mut this.layout.panes[usize::from(drawer)];
                    state.open = !state.open;
                    cx.notify();
                })),
            )
            .child(
                Button::new("pane-side")
                    .borderless(ButtonKind::Tertiary, cx)
                    .icon(IconName::ArrowRightLeft)
                    .label(if state.right {
                        "移动到左侧"
                    } else {
                        "移动到右侧"
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let state = &mut this.layout.panes[usize::from(drawer)];
                        state.right = !state.right;
                        cx.notify();
                    })),
            );
        let nav = |collapsed: bool, close_on_select: bool| {
            v_flex()
                .size_full()
                .gap_1()
                .px_2()
                .py_3()
                .when(!collapsed, |col| {
                    col.child(
                        h_flex()
                            .px_2()
                            .mb_1()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("工作邮箱"),
                            )
                            .child(
                                Button::new("pane-close")
                                    .small()
                                    .borderless(ButtonKind::Tertiary, cx)
                                    .icon(IconName::PanelLeftClose)
                                    .tooltip("收起导航")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.layout.panes[usize::from(drawer)].open = false;
                                        cx.notify();
                                    })),
                            ),
                    )
                })
                .children(
                    DESTINATIONS
                        .iter()
                        .enumerate()
                        .map(|(i, &(label, icon, _))| {
                            let id = if drawer {
                                "drawer-destination"
                            } else {
                                "split-destination"
                            };
                            NavigationItem::new((id, i), icon, label)
                                .selected(i == state.active)
                                .collapsed(collapsed)
                                .into_button(cx)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let state = &mut this.layout.panes[usize::from(drawer)];
                                    state.active = i;
                                    if close_on_select {
                                        state.open = false;
                                    }
                                    cx.notify();
                                }))
                        }),
                )
        };
        let body = v_flex()
            .id(if drawer { "drawer-body" } else { "split-body" })
            .test_support()
            .role(Role::Group)
            .aria_label(title)
            .min_w_0()
            .size_full()
            .p_4()
            .gap_2()
            .child(div().font_semibold().mb_2().child(title))
            .children(rows.into_iter().enumerate().map(|(index, title)| {
                h_flex()
                    .gap_2()
                    .py_2()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        Icon::new(IconName::FileText)
                            .small()
                            .text_color(cx.theme().muted_foreground),
                    )
                    .child(div().flex_1().min_w_0().truncate().child(title))
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(["今天", "昨天", "周一"][index]),
                    )
            }));
        let gallery = cx.entity();
        let split = SemiSplitView::new(
            if drawer {
                "drawer-example"
            } else {
                "split-example"
            },
            nav(false, false),
            body,
        )
        .placement(placement)
        .mode(mode)
        .open(state.open)
        .pane_size(px(168.))
        .overlay_pane(nav(false, true))
        .compact_pane(px(52.), nav(true, false))
        .on_dismiss(move |_, cx| {
            gallery.update(cx, |this, cx| {
                this.layout.panes[usize::from(drawer)].open = false;
                cx.notify();
            })
        });
        v_flex()
            .w_full()
            .gap_3()
            .p_2()
            .when(drawer, |col| col.child(mode_controls))
            .child(primary)
            .child(div().w_full().h(px(248.)).child(split))
            .child(muted(
                if drawer {
                    "覆盖模式可按 Esc 或点击遮罩收起。紧凑模式保留图标导航。"
                } else {
                    "当前分栏宽度不足 560 像素时，导航自动切换为覆盖模式。"
                },
                cx,
            ))
    }
}
