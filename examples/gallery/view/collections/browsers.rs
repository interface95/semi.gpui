use super::super::demo_group;
use super::{Gallery, status};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, IndexPath, Sizable as _,
        button::Button,
        h_flex,
        input::{Input, InputEvent, InputState},
        list::{ListDelegate, ListItem, ListState},
        tree::{TreeItem, TreeState},
        v_flex,
    },
    *,
};
use gpui_semi::{
    ButtonKind, Filled, SemanticColor, SemiButton as _, SemiCommand, SemiListBox, SemiMenu,
    SemiTag, SemiTreeView,
};

fn library(expanded: bool) -> Vec<TreeItem> {
    vec![
        TreeItem::new("tree-system", "设计系统")
            .expanded(expanded)
            .child(
                TreeItem::new("tree-tokens", "基础规范")
                    .expanded(expanded)
                    .child(TreeItem::new("tree-colors", "语义色"))
                    .child(TreeItem::new("tree-spacing", "间距规范"))
                    .child(TreeItem::new("tree-font", "字体与排版")),
            )
            .child(
                TreeItem::new("tree-components", "组件")
                    .expanded(expanded)
                    .child(TreeItem::new("tree-field", "输入框"))
                    .child(TreeItem::new("tree-button", "按钮")),
            ),
        TreeItem::new("tree-gallery", "示例应用")
            .expanded(expanded)
            .child(TreeItem::new("tree-index", "演示目录"))
            .child(TreeItem::new("tree-desktop", "桌面窗口")),
        TreeItem::new("tree-archive", "历史归档").disabled(true),
    ]
}

const THEMES: [(&str, &str, &str, SemanticColor); 8] = [
    ("sky", "晴空", "Sky", SemanticColor::Primary),
    ("sunset", "晚霞", "Sunset", SemanticColor::Warning),
    ("pine", "青松", "Pine", SemanticColor::Success),
    ("mist", "薄雾", "Mist", SemanticColor::Neutral),
    ("ocean", "远洋", "Ocean", SemanticColor::Info),
    ("coral", "珊瑚", "Coral", SemanticColor::Danger),
    ("grass", "春草", "Meadow", SemanticColor::Success),
    ("cloud", "云层", "Cloud", SemanticColor::Neutral),
];

struct Choices {
    visible: Vec<usize>,
    chosen: [bool; THEMES.len()],
    active: Option<usize>,
}

impl ListDelegate for Choices {
    type Item = ListItem;
    fn items_count(&self, _: usize, _: &App) -> usize {
        self.visible.len()
    }

    fn item_accessibility_label(&self, ix: IndexPath, _: &App) -> Option<SharedString> {
        let id = *self.visible.get(ix.row)?;
        let checked = if self.chosen[id] {
            "已选择"
        } else {
            "未选择"
        };
        Some(format!("{} · {checked}", THEMES[id].1).into())
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        let idx = *self.visible.get(ix.row)?;
        let (id, label, english, color) = THEMES[idx];
        let checked = self.chosen[idx];
        let indicator = if checked {
            IconName::SquareCheck
        } else {
            IconName::Square
        };
        Some(
            ListItem::new(format!("choice-{id}"))
                .h(px(40.))
                .rounded(cx.theme().radius)
                .aria_selected(checked)
                .child(
                    h_flex()
                        .w_full()
                        .gap_3()
                        .text_sm()
                        .child(Icon::new(indicator).small().text_color(if checked {
                            cx.theme().primary
                        } else {
                            cx.theme().muted_foreground
                        }))
                        .child(div().flex_1().child(label))
                        .child(SemiTag::new(english).color(color)),
                ),
        )
    }
    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.active = ix.and_then(|ix| self.visible.get(ix.row).copied());
    }

    fn confirm(&mut self, _: bool, _: &mut Window, _: &mut Context<ListState<Self>>) {
        if let Some(idx) = self.active {
            self.chosen[idx] = !self.chosen[idx];
        }
    }

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        h_flex()
            .size_full()
            .justify_center()
            .text_color(cx.theme().muted_foreground)
            .child("没有匹配的配色")
    }
}

pub(super) struct Browsers {
    tree: Entity<TreeState>,
    pinned: Option<SharedString>,
    list: Entity<ListState<Choices>>,
    filter: Entity<InputState>,
    _subscriptions: [Subscription; 3],
}

impl Browsers {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let tree = cx.new(|cx| TreeState::new(cx).items(library(true)));
        let choices = Choices {
            visible: (0..THEMES.len()).collect(),
            chosen: [false; THEMES.len()],
            active: None,
        };
        let list = cx.new(|cx| ListState::new(choices, window, cx));
        let filter = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("搜索配色名称")
                .clean_on_escape()
        });
        let search = cx.subscribe_in(
            &filter,
            window,
            |this, field, event: &InputEvent, window, cx| {
                if !matches!(event, InputEvent::Change) {
                    return;
                }
                let query = field.read(cx).value().trim().to_lowercase();
                this.collections.browsers.list.update(cx, |state, cx| {
                    state.delegate_mut().visible = THEMES
                        .iter()
                        .enumerate()
                        .filter_map(|(ix, (_, label, english, _))| {
                            (label.contains(&query) || english.to_lowercase().contains(&query))
                                .then_some(ix)
                        })
                        .collect();
                    state.set_selected_index(None, window, cx);
                    cx.notify();
                });
            },
        );
        let tree_change = cx.observe(&tree, |_, _, cx| cx.notify());
        let list_change = cx.observe(&list, |_, _, cx| cx.notify());
        Self {
            tree,
            list,
            filter,
            pinned: None,
            _subscriptions: [search, tree_change, list_change],
        }
    }
}

impl Gallery {
    pub(super) fn tree_demo(&self, cx: &Context<Self>) -> Div {
        let state = &self.collections.browsers;
        let expand = |id: &'static str, label: &'static str, open| {
            let tree = state.tree.clone();
            Button::new(id)
                .small()
                .borderless(ButtonKind::Primary, cx)
                .label(label)
                .on_click(move |_, window, cx| {
                    tree.update(cx, |tree, cx| {
                        let selected = tree.selected_item().map(|item| item.id.clone());
                        tree.set_items(library(open), cx);
                        let index = selected.and_then(|id| tree.index_of(&id));
                        tree.set_selected_index(index, cx);
                        tree.focus(window, cx);
                    })
                })
        };
        let header = h_flex()
            .w_full()
            .gap_2()
            .child(div().flex_1().child("资源目录"))
            .child(expand("tree-expand", "全部展开", true))
            .child(expand("tree-collapse", "全部收起", false));
        let selected = state
            .tree
            .read(cx)
            .selected_item()
            .map(|item| item.label.clone());
        let gallery = cx.weak_entity();
        let tree = SemiTreeView::new(&state.tree).into_tree().context_menu(
            move |_, entry, menu, _, cx| {
                let label = entry.item().label.clone();
                let pinned = gallery.upgrade().is_some_and(|view| {
                    view.read(cx).collections.browsers.pinned.as_ref() == Some(&label)
                });
                let gallery = gallery.clone();
                let action = SemiCommand::new(
                    "pin-tree",
                    if pinned {
                        "取消常用"
                    } else {
                        "标记为常用"
                    },
                    move |_, _, cx| {
                        if let Some(gallery) = gallery.upgrade() {
                            gallery.update(cx, |this, cx| {
                                this.collections.browsers.pinned = (!pinned).then(|| label.clone());
                                cx.notify();
                            });
                        }
                    },
                )
                .icon(IconName::Star);
                SemiMenu::new("目录操作", [action]).append_to(menu)
            },
        );
        let hint = selected
            .map(|name| format!("当前选择 · {name}"))
            .unwrap_or_else(|| "点击节点选择，右键可标记常用".to_owned());
        let pinned = state
            .pinned
            .as_ref()
            .map(|name| format!("常用 · {name}"))
            .unwrap_or_else(|| "暂无常用项".to_owned());
        demo_group(
            header,
            v_flex()
                .w_full()
                .gap_3()
                .child(div().w_full().h(px(340.)).child(tree))
                .child(
                    h_flex()
                        .gap_3()
                        .flex_wrap()
                        .child(status("tree-info", hint, cx))
                        .child(status("tree-pinned", pinned, cx)),
                ),
            cx,
        )
    }

    pub(super) fn list_demo(&self, cx: &Context<Self>) -> Div {
        let state = &self.collections.browsers;
        let model = state.list.read(cx).delegate();
        let count = model.chosen.iter().filter(|selected| **selected).count();
        let filter = Filled::new(
            Input::new(&state.filter)
                .id("choice-filter")
                .aria_label("搜索配色")
                .prefix(Icon::new(IconName::Search).small())
                .cleanable(true),
        );
        let list = state.list.clone();
        let clear = Button::new("choice-clear")
            .small()
            .borderless(ButtonKind::Primary, cx)
            .label("清空选择")
            .on_click(move |_, _, cx| {
                list.update(cx, |state, cx| {
                    state.delegate_mut().chosen.fill(false);
                    cx.notify();
                })
            });
        let header = h_flex()
            .w_full()
            .gap_2()
            .child(div().flex_1().child("多选列表"))
            .child(clear);
        let footer = h_flex()
            .gap_2()
            .flex_wrap()
            .child(status("choice-count", format!("已选择 {count} 项"), cx))
            .children(
                THEMES
                    .iter()
                    .enumerate()
                    .filter(|(idx, _)| model.chosen[*idx])
                    .map(|(_, (_, label, _, color))| SemiTag::new(*label).color(*color)),
            );
        demo_group(
            header,
            v_flex()
                .w_full()
                .gap_3()
                .child(filter)
                .child(
                    div()
                        .w_full()
                        .h(px(264.))
                        .child(SemiListBox::new(&state.list)),
                )
                .child(footer),
            cx,
        )
    }
}
