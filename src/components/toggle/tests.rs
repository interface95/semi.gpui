use super::{ToggleSize, ToggleSwitch};
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode, v_flex};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext, Context, IntoElement, ParentElement as _, Render, Role, Styled as _,
    TestAppContext, Window, base, px, size,
};

struct Demo {
    enabled: bool,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .items_start()
            .child(
                ToggleSwitch::new("wifi")
                    .accessibility_label("控制无线网络")
                    .label("无线网络")
                    .checked(self.enabled)
                    .on_change(cx.listener(|this, next: &bool, _, cx| {
                        this.enabled = *next;
                        cx.notify();
                    })),
            )
            .child(
                ToggleSwitch::new("small")
                    .size(ToggleSize::Small)
                    .accessibility_label("小号")
                    .accent(true),
            )
            .child(
                ToggleSwitch::new("large")
                    .size(ToggleSize::Large)
                    .accessibility_label("大号")
                    .symbols('关', '开')
                    .checked(true),
            )
            .child(
                ToggleSwitch::new("busy")
                    .loading(true)
                    .label("加载中")
                    .on_change(|_, _, _| panic!("加载时不能发出切换事件")),
            )
            .child(
                ToggleSwitch::new("disabled")
                    .disabled(true)
                    .label("禁用")
                    .on_change(|_, _, _| panic!("禁用时不能发出切换事件")),
            )
            .child(
                ToggleSwitch::new("accent-off")
                    .accessibility_label("停用的强调开关")
                    .accent(true)
                    .disabled(true),
            )
    }
}

#[gpui_kit::test]
fn native_switch_preserves_role_focus_state_and_dimensions(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    let handle = cx.open_window(size(px(380.), px(300.)), |window, cx| {
        let view = cx.new(|_| Demo { enabled: false });
        base::Root::new(view, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("wifi").role(), Some(Role::Switch));
        assert_eq!(window.find("wifi").label(), Some("控制无线网络"));
        assert_eq!(window.find("wifi").checked(), Some(false));
        assert_eq!(window.find("small").bounds().size, size(px(26.), px(16.)));
        assert_eq!(window.find("large").bounds().size, size(px(54.), px(32.)));
        assert_eq!(window.find("large").checked(), Some(true));
        for id in ["disabled", "busy"] {
            assert_eq!(window.find(id).disabled(), Some(true));
            window.click(id, cx);
        }

        window.press("tab", cx);
        assert_eq!(window.find("wifi").focused(), Some(true));
        window.press("space", cx);
        assert_eq!(window.find("wifi").checked(), Some(true));
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            Theme::change(mode, None, cx);
            window.render_frame(cx);
            window.hover("accent-off", cx);
            let off = window
                .find("accent-off")
                .bounds()
                .scale(window.scale_factor());
            let theme = cx.theme();
            let tint = theme
                .danger
                .opacity(if mode.is_dark() { 0.2 } else { 0.08 });
            let quads = window.painted_quads();
            assert!(
                quads
                    .iter()
                    .any(|q| q.bounds == off && q.background == tint.into())
            );
            assert!(
                quads
                    .iter()
                    .any(|q| q.bounds == off && q.border_color == theme.secondary_hover)
            );
            let knob = px(18.).scale(window.scale_factor());
            assert!(
                quads.iter().any(|q| {
                    q.bounds.size.width == knob
                        && q.bounds.center().y == off.center().y
                        && q.background == theme.switch_thumb.into()
                }),
                "禁用时的描边不应改变滑块的中心位置"
            );
            assert_eq!(window.find("wifi").checked(), Some(true));
            for (id, color) in [("small", cx.theme().danger), ("large", cx.theme().success)] {
                let bounds = window.find(id).bounds().scale(window.scale_factor());
                assert!(
                    window
                        .painted_quads()
                        .iter()
                        .any(|q| q.bounds == bounds && q.background == color.into())
                );
            }
        }
        window.hover("small", cx);
        for (id, color) in [
            ("small", cx.theme().danger_hover),
            ("large", cx.theme().success),
        ] {
            let bounds = window.find(id).bounds().scale(window.scale_factor());
            assert!(
                window
                    .painted_quads()
                    .iter()
                    .any(|q| q.bounds == bounds && q.background == color.into()),
                "{id} 的悬停状态错误"
            );
        }
        window.click("wifi", cx);
        assert_eq!(window.find("wifi").checked(), Some(false));
        crate::theme::apply_with_mode(
            crate::theme::CONTRAST_LIGHT,
            crate::theme::CONTRAST_DARK,
            ThemeMode::Dark,
            cx,
        )
        .unwrap();
        window.render_frame(cx);
        let off = window.find("wifi").bounds().scale(window.scale_factor());
        assert!(
            window.painted_quads().iter().any(|q| {
                q.bounds.center().y == off.center().y
                    && q.bounds.size.width == px(18.).scale(window.scale_factor())
                    && q.background == cx.theme().foreground.into()
            }),
            "高对比度暗色下关闭开关的滑块必须与轨道区分"
        );
    })
    .unwrap();
}
