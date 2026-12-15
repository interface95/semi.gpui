//! 通过独立宿主验证公共 API，不依赖 Gallery 的状态。
use super::{
    RefreshState, SemiCommand, SemiCommandBar, SemiListBox, SemiMenu, SemiRefreshContainer,
    SemiTableView, SemiTreeView, TableViewState,
};
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, ScrollDelta,
    Styled as _, TestAppContext, Window,
    assets::IconName,
    base,
    component::{
        IndexPath, h_flex,
        list::{ListDelegate, ListItem, ListState},
        tree::{TreeItem, TreeState},
        v_flex,
    },
    div, point, px, size,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use std::{cell::Cell, rc::Rc};

struct Options;
impl ListDelegate for Options {
    type Item = ListItem;
    fn items_count(&self, _: usize, _: &App) -> usize {
        2
    }
    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        Some(ListItem::new(("option", ix.row)).child(ix.row.to_string()))
    }
    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }
}

struct Demo {
    tree: Entity<TreeState>,
    list: Entity<ListState<Options>>,
    table: Entity<TableViewState>,
    refresh: Entity<RefreshState>,
    interactions: Rc<Cell<u32>>,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let interactions = self.interactions.clone();
        let command = SemiCommand::new("quick", "执行", move |_, _, _| {
            interactions.set(interactions.get() + 1)
        })
        .icon(IconName::Check)
        .disabled(false)
        .checked(true);
        let menu = SemiMenu::new("命令", [command.clone()]);
        let bar = SemiCommandBar::new("bar", [command.clone(), command.clone(), command])
            .item_width(px(92.));
        let table = SemiTableView::new("simple", &self.table)
            .resizable(true)
            .accessibility_label("清单")
            .row(["颜色", "深蓝"])
            .row(["尺寸", "12"]);
        let refresh = SemiRefreshContainer::new("pull", &self.refresh)
            .child(div().w_full().h(px(120.)).child("刷新区域"));
        v_flex()
            .size_full()
            .child(
                h_flex()
                    .child(menu.clone().trigger("trigger", cx))
                    .child(menu.attach(div().w(px(110.)).h(px(32.)).child("右键菜单"))),
            )
            .child(div().w(px(166.)).child(bar))
            .child(
                div()
                    .w_full()
                    .h(px(110.))
                    .child(SemiTreeView::new(&self.tree).compact(true)),
            )
            .child(
                div()
                    .w_full()
                    .h(px(82.))
                    .child(SemiListBox::new(&self.list).search_placeholder("搜索")),
            )
            .child(table)
            .child(div().h(px(80.)).w_full().child(refresh))
    }
}

#[gpui_kit::test]
fn collections_keep_native_events_and_render_in_a_minimal_host(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    let interactions = Rc::new(Cell::new(0));
    let refresh = cx.update(|cx| cx.new(|_| RefreshState::default()));
    let table = cx.update(|cx| cx.new(|_| TableViewState::new([("类别", 2.), ("值", 1.)])));
    let handle = cx.open_window(size(px(600.), px(600.)), |window, cx| {
        let tree = cx.new(|cx| {
            TreeState::new(cx).items(vec![
                TreeItem::new("folder", "文件夹").child(TreeItem::new("doc", "文件")),
            ])
        });
        let list = cx.new(|cx| ListState::new(Options, window, cx));
        let view = cx.new(|_| Demo {
            tree,
            list,
            table: table.clone(),
            refresh: refresh.clone(),
            interactions: interactions.clone(),
        });
        base::Root::new(view, window, cx)
    });
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("folder", cx);
        assert!(window.find("doc").visible());
        window.click("doc", cx);
        assert!(window.find(("option", 0usize)).visible());
        window.click("quick", cx);
        assert_eq!(interactions.get(), 1);
        window.click("trigger", cx);
        assert!(window.find("popup-menu").visible());
        window.press("down", cx);
        window.press("enter", cx);
        assert_eq!(interactions.get(), 2);
        window.click("bar-overflow", cx);
        assert!(window.find("popup-menu").visible());
        window.press("escape", cx);
        let grip = window.find(("table-grip", 0usize)).bounds().center();
        window.drag(grip, point(grip.x - px(30.), grip.y), cx);
        table.update(cx, |table, cx| table.reset(true, cx));
        let scroll = |y| ScrollDelta::Pixels(point(px(0.), px(y)));
        window.scroll("pull", scroll(-6.), cx);
        window.scroll("pull", scroll(15.), cx);
        window.scroll("pull", scroll(42.), cx);
        window.scroll("pull", scroll(42.), cx);
        assert!(refresh.read(cx).is_refreshing());
        refresh.update(cx, |state, cx| {
            state.request(cx);
            state.finish(cx);
        });
        assert!(!refresh.read(cx).is_refreshing());
        crate::toggle_mode(cx);
        window.render_frame(cx);
        assert!(window.find_by_label("清单").visible());
    })
    .unwrap();
}
