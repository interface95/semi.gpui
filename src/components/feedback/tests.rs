use super::FeedbackKind;
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode, WindowExt as _};
use gpui_kit::test::{TestAppContextExt as _, TestWindowExt as _};
use gpui_kit::{
    AppContext as _, Empty, Role, Styled as _, TestAppContext, VisualTestContext, base, px, size,
};
use std::time::Duration;

#[gpui_kit::test]
fn alerts_keep_neutral_text_over_the_current_semantic_fill(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            Theme::change(mode, None, cx);
            let theme = cx.theme();
            for (kind, color) in [
                (FeedbackKind::Info, theme.info),
                (FeedbackKind::Success, theme.success),
                (FeedbackKind::Warning, theme.warning),
                (FeedbackKind::Error, theme.danger),
            ] {
                let mut alert = kind.alert("alert", "内容", cx);
                assert_eq!(alert.style().text.color, Some(theme.foreground));
                assert_eq!(alert.style().background, Some(color.opacity(0.1).into()));
            }
        }
    });
}

#[gpui_kit::test]
async fn both_notification_styles_render_in_a_host_without_the_gallery(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    for light in [false, true] {
        let handle = cx.open_window(size(px(640.), px(480.)), |window, cx| {
            let view = cx.new(|_| Empty);
            base::Root::new(view, window, cx)
        });
        let mut screen = VisualTestContext::from_window(handle.into(), cx);
        screen.simulate_accessibility_activation();
        screen.update(|window, cx| {
            let note = if light {
                FeedbackKind::Success.light_notification("保存完成", "配色已更新")
            } else {
                FeedbackKind::Success.notification("保存完成", "配色已更新")
            };
            window.push_notification(note.autohide(false), cx);
        });
        cx.wait_for(handle.into(), Duration::from_secs(1), |window, _| {
            window.try_find("notification").is_some()
        })
        .await;
        screen.update(|window, cx| {
            let card = window.find("notification");
            assert_eq!(card.role(), Some(Role::Alert));
            let tree = window.debug_a11y_tree_json().unwrap();
            assert!(tree.contains("保存完成") && tree.contains("配色已更新"));
            let theme = cx.theme();
            let (fill, edge) = if light {
                (
                    theme.background.blend(theme.success.opacity(0.1)),
                    theme.success,
                )
            } else {
                (theme.popover, theme.border)
            };
            let width = card.bounds().scale(window.scale_factor()).size.width;
            let quads = window.painted_quads();
            assert!(
                quads
                    .iter()
                    .any(|q| q.bounds.size.width == width && q.background == fill.into())
            );
            assert!(
                quads
                    .iter()
                    .any(|q| q.bounds.size.width == width && q.border_color == edge)
            );
        });
    }
}
