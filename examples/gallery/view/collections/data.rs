use super::super::demo_group;
use super::{Gallery, status};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, Sizable as _, button::Button, checkbox::Checkbox,
        h_flex, v_flex,
    },
    *,
};
use gpui_semi::{
    ButtonKind, RefreshRequested, RefreshState, SemanticColor, SemiButton as _,
    SemiRefreshContainer, SemiTableView, SemiTag, TableViewState,
};
use std::time::Duration;

pub(super) struct Data {
    table: Entity<TableViewState>,
    even: bool,
    resize: bool,
    refresh: Entity<RefreshState>,
    version: usize,
    _events: Subscription,
}

impl Data {
    pub(super) fn new(cx: &mut Context<Gallery>) -> Self {
        let table = cx.new(|_| {
            TableViewState::new([
                ("里程碑", 2.2),
                ("负责人", 1.3),
                ("工作项", 1.1),
                ("进度", 1.),
            ])
        });
        let refresh = cx.new(|_| RefreshState::default());
        let events = cx.subscribe(&refresh, |_, _, _: &RefreshRequested, cx| {
            let loading = cx.background_executor().timer(Duration::from_millis(750));
            cx.spawn(async move |gallery, cx| {
                loading.await;
                // 演示数据只属于当前窗口，关闭窗口后不再更新。
                if let Some(gallery) = gallery.upgrade() {
                    gallery.update(cx, |gallery, cx| {
                        let data = &mut gallery.collections.data;
                        data.version += 1;
                        data.refresh.update(cx, |state, cx| state.finish(cx));
                        cx.notify();
                    });
                }
            })
            .detach();
            cx.notify();
        });
        Self {
            table,
            even: false,
            resize: true,
            refresh,
            version: 0,
            _events: events,
        }
    }
}

const TASKS: [(&str, &str, usize, usize); 7] = [
    ("组件清单", "周晴", 24, 100),
    ("图标规范", "许澄", 36, 86),
    ("暗色配色", "林晓", 18, 72),
    ("输入体验", "陈鹿", 12, 50),
    ("键盘导航", "林晓", 10, 40),
    ("快捷操作", "许澄", 8, 25),
    ("发布说明", "陈鹿", 6, 0),
];

impl Gallery {
    pub(super) fn table_demo(&self, cx: &Context<Self>) -> Div {
        let data = &self.collections.data;
        let controls = h_flex()
            .w_full()
            .flex_wrap()
            .gap_4()
            .child(
                Checkbox::new("table-even")
                    .label("等宽列")
                    .checked(data.even)
                    .on_change(cx.listener(|this, checked: &bool, _, cx| {
                        let data = &mut this.collections.data;
                        data.even = *checked;
                        data.table.update(cx, |state, cx| state.reset(*checked, cx));
                        cx.notify();
                    })),
            )
            .child(
                Checkbox::new("table-resize")
                    .label("允许拖动列宽")
                    .checked(data.resize)
                    .on_change(cx.listener(|this, checked: &bool, _, cx| {
                        this.collections.data.resize = *checked;
                        cx.notify();
                    })),
            );
        let mut table = SemiTableView::new("milestones", &data.table)
            .accessibility_label("项目进度")
            .resizable(data.resize);
        for (name, owner, count, value) in TASKS {
            let color = match value {
                100 => SemanticColor::Success,
                50.. => SemanticColor::Primary,
                1.. => SemanticColor::Warning,
                _ => SemanticColor::Neutral,
            };
            table = table.row([
                div()
                    .min_w_0()
                    .text_ellipsis()
                    .child(name)
                    .into_any_element(),
                div().child(owner).into_any_element(),
                div().child(count.to_string()).into_any_element(),
                SemiTag::new(format!("{value}%"))
                    .color(color)
                    .into_any_element(),
            ]);
        }
        demo_group(
            "项目进度",
            v_flex()
                .w_full()
                .gap_3()
                .child(controls)
                .child(table)
                .child(status(
                    "table-help",
                    "拖动表头分隔线可调整相邻列，切换等宽列可重置列宽。",
                    cx,
                )),
            cx,
        )
    }

    pub(super) fn refresh_demo(&self, cx: &Context<Self>) -> Div {
        let data = &self.collections.data;
        let refreshing = data.refresh.read(cx).is_refreshing();
        let state = data.refresh.clone();
        let action = Button::new("refresh-now")
            .light(ButtonKind::Primary, cx)
            .small()
            .icon(IconName::RefreshCw)
            .label(if refreshing { "刷新中" } else { "刷新" })
            .loading(refreshing)
            .disabled(refreshing)
            .on_click(move |_, _, cx| state.update(cx, |state, cx| state.request(cx)));
        let summary = if refreshing {
            "正在同步…".to_owned()
        } else {
            format!("已刷新 {} 次", data.version)
        };
        let header = h_flex()
            .w_full()
            .gap_3()
            .child(div().flex_1().child("团队动态"))
            .child(status("refresh-status", summary, cx))
            .child(action);
        let items = (0..12).map(|index| {
            let task = (data.version + TASKS.len() - index % TASKS.len()) % TASKS.len();
            let (name, owner, _, _) = TASKS[task];
            let when = if index == 0 {
                "刚刚".to_owned()
            } else {
                format!("{} 分钟前", index * 3)
            };
            h_flex()
                .w_full()
                .flex_none()
                .h(px(48.))
                .px_3()
                .gap_2()
                .border_b_1()
                .border_color(cx.theme().border)
                .child(div().text_color(cx.theme().primary).child(owner))
                .child(
                    div()
                        .flex_1()
                        .text_ellipsis()
                        .child(format!("更新了「{name}」")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(when),
                )
        });
        let body = SemiRefreshContainer::new("refresh-body", &data.refresh).children(items);
        demo_group(
            header,
            v_flex()
                .w_full()
                .gap_3()
                .child(status(
                    "refresh-help",
                    "滚动到列表顶部后继续下拉，或点击刷新。",
                    cx,
                ))
                .child(div().h(px(280.)).w_full().child(body)),
            cx,
        )
    }
}
