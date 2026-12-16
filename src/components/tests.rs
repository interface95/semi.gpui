use crate::{Field, FieldAppearance, Filled, NavigationItem, styles::Density};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Theme,
    input::{Input, InputState},
    v_flex,
};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    TestAppContext, Window, base, px, rgb, size,
};

struct Controls {
    enabled: Entity<InputState>,
    disabled: Entity<InputState>,
    outlined: Entity<InputState>,
    disabled_outline: Entity<InputState>,
    plain: Entity<InputState>,
}

impl Render for Controls {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .child(
                NavigationItem::new("home", IconName::Check, "首页")
                    .suffix("Home")
                    .selected(true),
            )
            .child(NavigationItem::new("search", IconName::Search, "搜索").collapsed(true))
            .child(
                Filled::new(Input::new(&self.enabled).id("enabled"))
                    .single_line_size(gpui_kit::component::Size::Large),
            )
            .child(
                Field::new(Input::new(&self.outlined).id("outlined"))
                    .appearance(FieldAppearance::Bordered),
            )
            .child(
                Field::new(
                    Input::new(&self.disabled_outline)
                        .id("disabled-outline")
                        .disabled(true),
                )
                .appearance(FieldAppearance::Bordered)
                .disabled(true),
            )
            .child(
                Field::new(Input::new(&self.plain).id("plain")).appearance(FieldAppearance::Plain),
            )
            .child(
                Filled::new(Input::new(&self.disabled).id("disabled").disabled(true))
                    .disabled(true),
            )
    }
}

#[gpui_kit::test]
fn controls_use_the_hosts_current_colors_without_gallery_state(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    let handle = cx.open_window(size(px(320.), px(320.)), |window, cx| {
        let controls = cx.new(|cx| Controls {
            outlined: cx.new(|cx| InputState::new(window, cx)),
            disabled_outline: cx.new(|cx| InputState::new(window, cx)),
            plain: cx.new(|cx| InputState::new(window, cx)),
            enabled: cx.new(|cx| InputState::new(window, cx)),
            disabled: cx.new(|cx| InputState::new(window, cx)),
        });
        base::Root::new(controls, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        Theme::update(cx, |theme| {
            theme.secondary = rgb(0xddeecc).into();
            theme.secondary_hover = rgb(0xaaddbb).into();
        });
        window.render_frame(cx);
        assert_eq!(window.find("home").label(), Some("首页 Home"));
        assert_eq!(window.find("home").selected(), Some(true));
        assert_eq!(window.find("search").label(), Some("搜索"));
        assert_eq!(window.find("search").selected(), Some(false));
        assert_eq!(window.find("search").description(), None);
        assert_eq!(window.find("enabled").bounds().size.height, px(40.));

        let outlined = window
            .find("outlined")
            .bounds()
            .scale(window.scale_factor());
        assert!(
            window
                .painted_quads()
                .iter()
                .any(|quad| { quad.bounds == outlined && quad.border_color == cx.theme().input })
        );
        window.hover("outlined", cx);
        assert!(
            window.painted_quads().iter().any(|quad| {
                quad.bounds == outlined && quad.border_color == cx.theme().primary_hover
            }),
            "描边输入框在悬停时应当强化边框"
        );
        window.click("outlined", cx);
        assert!(
            window
                .painted_quads()
                .iter()
                .any(|quad| { quad.bounds == outlined && quad.border_color == cx.theme().ring }),
            "聚焦时应由输入控件绘制焦点框"
        );
        assert_eq!(
            window
                .find("outlined")
                .bounds()
                .scale(window.scale_factor()),
            outlined
        );
        window.hover("plain", cx);
        let plain = window.find("plain").bounds().scale(window.scale_factor());
        assert!(!window.painted_quads().iter().any(|quad| {
            quad.bounds == plain && quad.background == cx.theme().secondary_hover.into()
        }));

        window.hover("disabled-outline", cx);
        let disabled = window
            .find("disabled-outline")
            .bounds()
            .scale(window.scale_factor());
        assert!(
            window
                .painted_quads()
                .iter()
                .any(|quad| { quad.bounds == disabled && quad.border_color == cx.theme().input })
        );
        assert!(!window.painted_quads().iter().any(|quad| {
            quad.bounds == disabled && quad.border_color == cx.theme().primary_hover
        }));

        for (id, fill) in [
            ("enabled", cx.theme().secondary_hover),
            ("disabled", cx.theme().secondary.opacity(0.4)),
        ] {
            window.hover(id, cx);
            let bounds = window.find(id).bounds().scale(window.scale_factor());
            assert!(
                window
                    .painted_quads()
                    .iter()
                    .any(|q| { q.bounds == bounds && q.background == fill.into() }),
                "{id} 的填充颜色应当遵循主题和禁用状态"
            );
        }
    })
    .unwrap();
}

#[test]
fn compact_layout_reduces_only_row_height_and_spacing() {
    assert_eq!(Density::Regular.row_height(), px(36.));
    assert_eq!(Density::Compact.row_height(), px(32.));
    assert_eq!(Density::Regular.section_gap(), px(10.));
    assert_eq!(Density::Compact.section_gap(), px(8.));
}
