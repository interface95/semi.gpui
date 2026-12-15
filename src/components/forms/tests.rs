use super::{
    AutoCompleteBox, AutoCompleteState, ButtonSpinner, DataValidationErrors, NumericUpDown,
    SpinDirection, SpinnerPlacement,
};
use crate::FieldAppearance;
use gpui_kit::component::{
    Icon, IconName, Sizable as _, Size, Theme, ThemeMode, input::InputState, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Role,
    Styled as _, TestAppContext, VisualTestContext, Window, base, px, size,
};

struct Host {
    count: Entity<InputState>,
    locked: Entity<InputState>,
    field: AutoCompleteState,
    spin: usize,
    split: bool,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let field = AutoCompleteBox::new("query", &self.field)
            .accessibility_label("关键词")
            .cleanable(true)
            .disabled(false)
            .appearance(FieldAppearance::Bordered)
            .with_size(Size::Medium);
        let invalid = self.field.input().read(cx).value().is_empty();
        v_flex()
            .p_3()
            .w(px(280.))
            .gap_3()
            .child(
                DataValidationErrors::new("problem", field)
                    .when(invalid, |message| message.error("关键词不能为空")),
            )
            .child(
                NumericUpDown::new("count", &self.count)
                    .prefix("¥")
                    .suffix("元")
                    .split(self.split)
                    .accessibility_label("价格")
                    .appearance(if self.split {
                        FieldAppearance::Bordered
                    } else {
                        FieldAppearance::Filled
                    }),
            )
            .child(
                NumericUpDown::new("locked", &self.locked)
                    .disabled(true)
                    .stepper(false)
                    .appearance(FieldAppearance::Plain)
                    .small(),
            )
            .child(
                ButtonSpinner::new("source", format!("项目 {}", self.spin))
                    .accessibility_label("预设")
                    .large()
                    .placement(if self.split {
                        SpinnerPlacement::Split
                    } else {
                        SpinnerPlacement::Left
                    })
                    .disabled(false)
                    .show_buttons(true)
                    .on_spin(cx.listener(|host, direction: &SpinDirection, _, cx| {
                        match direction {
                            SpinDirection::Increase => host.spin += 1,
                            SpinDirection::Decrease => host.spin -= 1,
                        }
                        host.split = !host.split;
                        cx.notify();
                    })),
            )
            .child(
                ButtonSpinner::new("locked-spin", "未启用")
                    .disabled(true)
                    .child(Icon::new(IconName::Check))
                    .child("未启用"),
            )
    }
}

fn open(cx: &mut TestAppContext) -> VisualTestContext {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    let handle = cx.open_window(size(px(480.), px(560.)), |window, cx| {
        let host = cx.new(|cx| {
            let query = cx.new(|cx| InputState::new(window, cx).placeholder("搜索"));
            Host {
                field: AutoCompleteState::new(&query, ["Rust", "Ruby", "Go"], window, cx),
                count: cx.new(|cx| {
                    InputState::new(window, cx)
                        .default_value("0.25")
                        .step(0.25)
                        .min(0.)
                        .max(0.5)
                }),
                locked: cx.new(|cx| InputState::new(window, cx).default_value("3")),
                spin: 2,
                split: false,
            }
        });
        base::Root::new(host, window, cx)
    });
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    screen.update(|window, _| window.activate_window());
    screen.run_until_parked();
    screen
}

fn frame(screen: &mut VisualTestContext, action: impl FnOnce(&mut Window, &mut App)) {
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        action(window, cx);
    });
}

#[gpui_kit::test]
fn form_preserves_text_on_escape_and_completes_case_insensitively(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("problem").role(), Some(Role::Alert));
        assert_eq!(window.find("problem").label(), Some("关键词不能为空"));
        window.click("query", cx);
        window.input("rU", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("query").expanded(), Some(true));
        assert!(window.find(("suggestion", 1usize)).visible());
        window.press("escape", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("query").value(), Some("rU"));
        assert!(window.try_find(("suggestion", 0usize)).is_none());
        window.input("b", cx);
    });
    frame(&mut screen, |window, cx| {
        window.press("down", cx);
        window.press("enter", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("query").value(), Some("Ruby"));
        assert_eq!(window.find("query").focused(), Some(true));
        assert!(window.try_find(("suggestion", 0usize)).is_none());
        Theme::change(ThemeMode::Dark, None, cx);
    });
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("query").value(), Some("Ruby"));
        assert!(window.try_find("problem").is_none());
    });
}

#[gpui_kit::test]
fn decimal_step_respects_bounds_and_disabled_fields(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    frame(&mut screen, |window, cx| {
        window.click("locked", cx);
        window.press("up", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("locked").value(), Some("3"));
        window.click("count", cx);
        window.press("up", cx);
        window.press("up", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("count").value(), Some("0.50"));
        assert_eq!(window.find("increment").disabled(), Some(true));
        window.click("decrement", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("count").value(), Some("0.25"));
        window.press("down", cx);
    });
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("count").value(), Some("0.00"));
        assert_eq!(window.find("decrement").disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn spinner_emits_once_per_step_and_preserves_arbitrary_content(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    frame(&mut screen, |window, cx| {
        assert_eq!(
            window.within("locked-spin").find("spin-down").disabled(),
            Some(true)
        );
        window.within("source").click("spin-up", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("source").value(), Some("项目 3"));
        window.within("source").click("spin-down", cx);
    });
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("source").value(), Some("项目 2"));
        assert_eq!(window.find("locked-spin").value(), Some("未启用"));
    });
}
