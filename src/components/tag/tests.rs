use super::{SemanticColor, SemiTag, TagAppearance};
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode, v_flex};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Context, IntoElement, ParentElement as _, Render, Role, Styled as _,
    TestAppContext, Window, base, px, size,
};

struct Sample {
    selected: bool,
    removed: bool,
}

impl Render for Sample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let toggle = SemiTag::new("Rust")
            .color(SemanticColor::Primary)
            .appearance(TagAppearance::Solid)
            .selectable("topic", self.selected, cx)
            .on_change({
                let sample = cx.entity();
                move |state, _, _, cx| {
                    sample.update(cx, |sample, cx| {
                        sample.selected = state == base::CheckboxState::Checked;
                        cx.notify();
                    });
                }
            });
        let mut tags = v_flex().items_start().gap_3().p_4().child(toggle);
        if !self.removed {
            tags = tags.child(SemiTag::new("GPUI").large().circle().closable(
                "remove",
                cx.listener(|this, _, _, cx| {
                    this.removed = true;
                    cx.notify();
                }),
                cx,
            ));
        }
        tags.child(SemiTag::new("固定").large().selectable("large", false, cx))
            .child(SemiTag::new("已完成").icon(gpui_kit::component::IconName::Check))
    }
}

#[gpui_kit::test]
fn tags_support_keyboard_control_and_keep_their_size(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    let handle = cx.open_window(size(px(420.), px(250.)), |window, cx| {
        let view = cx.new(|_| Sample {
            selected: false,
            removed: false,
        });
        base::Root::new(view, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let normal = window.find("topic");
        assert_eq!(normal.role(), Some(Role::CheckBox));
        assert_eq!(normal.label(), Some("Rust"));
        assert_eq!(normal.bounds().size.height, px(20.));
        let bounds = normal.bounds().scale(window.scale_factor());
        assert!(
            !window
                .painted_quads()
                .iter()
                .any(|q| { q.bounds == bounds && q.background == cx.theme().primary.into() }),
            "未选中的实色标签应与选中态有明显区别"
        );
        assert_eq!(window.find("large").bounds().size.height, px(24.));
        window.press("tab", cx);
        window.press("space", cx);
        assert_eq!(window.find("topic").checked(), Some(true));
        assert_eq!(window.find("topic").bounds().size, normal.bounds().size);
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            Theme::change(mode, None, cx);
            window.render_frame(cx);
            let bounds = window.find("topic").bounds().scale(window.scale_factor());
            assert!(
                window
                    .painted_quads()
                    .iter()
                    .any(|q| { q.bounds == bounds && q.background == cx.theme().primary.into() })
            );
        }
        window.press("tab", cx);
        assert_eq!(window.find("remove").role(), Some(Role::Button));
        assert_eq!(window.find("remove").label(), Some("移除 GPUI"));
        window.press("enter", cx);
        assert!(window.try_find("remove").is_none());
    })
    .unwrap();
}

#[gpui_kit::test]
fn tag_variants_follow_the_current_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            Theme::change(mode, None, cx);
            let theme = cx.theme();
            for (kind, expected) in [
                (SemanticColor::Neutral, theme.muted_foreground),
                (SemanticColor::Primary, theme.primary),
                (SemanticColor::Info, theme.info),
                (SemanticColor::Success, theme.success),
                (SemanticColor::Warning, theme.warning),
                (SemanticColor::Danger, theme.danger),
            ] {
                let (solid, ink, _) = TagAppearance::Solid.colors(kind, theme);
                assert_eq!(solid, expected);
                assert_ne!(ink, solid);
                let (light, text, border) = TagAppearance::Light.colors(kind, theme);
                assert_ne!(light, solid);
                assert_eq!(border, theme.transparent);
                let (ghost, outline, edge) = TagAppearance::Ghost.colors(kind, theme);
                assert_eq!(ghost, theme.transparent);
                assert_eq!(outline, text);
                assert_ne!(edge, theme.transparent);
            }
        }
    });
}
