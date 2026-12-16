use super::ChoiceItem;
use gpui_kit::component::{ActiveTheme as _, Size, Theme, ThemeMode};
use gpui_kit::{Styled as _, TestAppContext, px};

#[gpui_kit::test]
fn choice_surfaces_follow_the_current_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            Theme::change(mode, None, cx);
            let theme = cx.theme();
            let mut idle = ChoiceItem::new("new", "macOS").checkbox_card(cx);
            assert_eq!(idle.style().border_color, Some(theme.border));
            assert_eq!(idle.style().background, None);
            let mut radio = ChoiceItem::new("regular", "默认").radio(cx);
            assert_eq!(radio.style().text.line_height, Some(px(20.).into()));
            let mut locked = ChoiceItem::new("locked", "锁定").disabled(true).radio(cx);
            assert_eq!(locked.style().text.color, Some(theme.muted_foreground));
            let mut segment = ChoiceItem::new("next", "月").segment(Size::Medium, cx);
            assert_eq!(segment.style().background, None);
            let mut locked_segment = ChoiceItem::new("locked-next", "月")
                .disabled(true)
                .segment(Size::Medium, cx);
            assert_eq!(
                locked_segment.style().text.color,
                Some(theme.muted_foreground.opacity(0.55))
            );
            let mut card = ChoiceItem::new("os", "Linux")
                .checked(true)
                .checkbox_card(cx);
            assert_eq!(card.style().border_color, Some(theme.primary));
            assert_eq!(
                card.style().background,
                Some(theme.primary.opacity(0.1).into())
            );
            let mut pure = ChoiceItem::new("lang", "Rust")
                .checked(true)
                .indicator(false)
                .radio_card(cx);
            assert_eq!(pure.style().border_color, Some(theme.primary));
            let mut disabled = ChoiceItem::new("old", "UI")
                .disabled(true)
                .checked(true)
                .radio_card(cx);
            assert_eq!(
                disabled.style().border_color,
                Some(theme.primary.opacity(0.4))
            );
            for (size, padding) in [(Size::Small, 2.), (Size::Medium, 4.), (Size::Large, 6.)] {
                let mut segment = ChoiceItem::new("time", "Week")
                    .checked(true)
                    .segment(size, cx);
                assert_eq!(segment.style().padding.top, Some(px(padding).into()));
                let selected = if theme.is_dark() {
                    theme.popover
                } else {
                    theme.background
                };
                assert_eq!(segment.style().background, Some(selected.into()));
            }
        }
    });
}
