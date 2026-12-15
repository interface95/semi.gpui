//! 同一组图标和内容展示不同的标签栏外观。各栏的选中项彼此独立。

use super::{Gallery, demo_group};
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Icon, h_flex,
    tab::{Tab, TabBar, TabVariant},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

const STYLES: [(&str, &str, TabVariant); 4] = [
    ("tabs-line", "线条式 Line", TabVariant::Underline),
    ("tabs-card", "卡片式 Card", TabVariant::Tab),
    ("tabs-button", "按钮式 Button", TabVariant::Segmented),
    ("tabs-scroll", "滚动与溢出菜单", TabVariant::Folder),
];

const ITEMS: [(&str, IconName, Option<&str>); 4] = [
    (
        "文档",
        IconName::File,
        Some("查看控件属性、样式与交互示例。"),
    ),
    (
        "快速起步",
        IconName::Globe,
        Some("初始化 GPUI Kit，再调用 gpui_semi::init 启用主题。"),
    ),
    ("无效", IconName::CircleX, None),
    (
        "帮助",
        IconName::CircleQuestionMark,
        Some("使用左侧搜索快速定位组件，或在右上角切换主题。"),
    ),
];

const DEMOS: [&str; 12] = [
    "按钮",
    "复选框",
    "单选按钮",
    "切换开关",
    "文本框",
    "组合框",
    "滑块",
    "选项卡控件",
    "标签",
    "徽章",
    "头像",
    "进度条",
];

#[derive(Default)]
pub(super) struct Tabs {
    current: [usize; STYLES.len()],
    scroll: ScrollHandle,
}

fn tab_item((label, icon, content): (&'static str, IconName, Option<&str>)) -> Tab {
    // Kit 的 Tab::icon 只绘制图标。将图标和文字作为同一个内容块，保持选中背景居中。
    let title = h_flex()
        .gap_1p5()
        .items_center()
        .when(content.is_none(), |row| row.opacity(0.5))
        .child(Icon::new(icon).size_4())
        .child(label);
    Tab::new()
        .aria_label(label)
        .child(title)
        .disabled(content.is_none())
}

impl Gallery {
    pub(super) fn render_tabs(&self, cx: &Context<Self>) -> Div {
        let groups = STYLES
            .into_iter()
            .enumerate()
            .map(|(row, (id, title, variant))| {
                let index = self.tabs.current[row];
                let bar = TabBar::new(id)
                    .with_variant(variant)
                    .selected_index(index)
                    .on_click(cx.listener(move |this, index: &usize, _, cx| {
                        this.tabs.current[row] = *index;
                        cx.notify();
                    }));
                let (bar, description) = if variant == TabVariant::Folder {
                    let bar = bar
                        .menu(true)
                        .track_scroll(&self.tabs.scroll)
                        .children(DEMOS.map(|label| Tab::new().label(label)));
                    (
                        bar,
                        format!("{} / {}　{}", index + 1, DEMOS.len(), DEMOS[index]),
                    )
                } else {
                    (
                        bar.children(ITEMS.map(tab_item)),
                        ITEMS[index].2.unwrap_or_default().to_owned(),
                    )
                };
                let panel = v_flex().w_full().min_w_0().gap_3().child(bar).child(
                    div()
                        .text_color(cx.theme().muted_foreground)
                        .child(description),
                );
                demo_group(title, panel, cx)
            });
        v_flex().w_full().gap_2().children(groups)
    }
}
