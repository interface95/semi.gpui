use super::{SemiIcon, SemiIconStyle};
use gpui_kit::{
    SvgRenderer,
    component::{Icon, button::Button},
};
use std::{collections::HashSet, sync::Arc};

#[test]
fn catalog_preserves_exact_keys_styles_and_categories() {
    let mut keys = HashSet::new();
    let mut categories = HashSet::new();
    let mut counts = [0; 3];
    for &icon in SemiIcon::ALL {
        assert!(keys.insert(icon.key()), "{}", icon.key());
        assert_eq!(icon.key(), format!("SemiIcon{}", icon.name()));
        assert_eq!(SemiIcon::from_key(icon.key()), Some(icon));
        assert!(!icon.category().is_empty());
        categories.insert(icon.category());
        match icon.style() {
            SemiIconStyle::Fill => counts[0] += 1,
            SemiIconStyle::Stroked => counts[1] += 1,
            SemiIconStyle::Ai => counts[2] += 1,
        }
    }
    assert_eq!(counts, [312, 192, 8]);
    assert_eq!(categories.len(), 24);
    assert_eq!(SemiIcon::CATEGORIES.len(), categories.len());
    assert_eq!(categories, SemiIcon::CATEGORIES.iter().copied().collect());
    assert_eq!(SemiIcon::Alarm.category(), "Time");
    assert_eq!(SemiIcon::AIStroked.style(), SemiIconStyle::Ai);
    assert_eq!(
        SemiIcon::from_key("SemiIconCheckBoxTick"),
        Some(SemiIcon::CheckBoxTick)
    );
    assert_eq!(
        SemiIcon::from_key("SemiIconCheckboxTick"),
        Some(SemiIcon::CheckboxTick)
    );
    assert_eq!(SemiIcon::from_key("SemiIconNotInThisSet"), None);
}

#[test]
fn every_icon_rasterizes_without_an_asset_source() {
    let renderer = SvgRenderer::new(Arc::new(()));
    for &icon in SemiIcon::ALL {
        let image = renderer
            .render_single_frame(icon.svg(), 1.)
            .unwrap_or_else(|error| panic!("{}: {error}", icon.key()));
        let (pixels, remainder) = image.as_bytes(0).expect("首帧").as_chunks::<4>();
        assert!(remainder.is_empty());
        assert!(
            pixels.iter().any(|pixel| pixel[3] > 0),
            "{} 空白",
            icon.key()
        );
        assert!(
            pixels.iter().any(|pixel| pixel[3] == 0),
            "{} 未保留透明背景",
            icon.key()
        );
    }
}

#[test]
fn icon_and_button_accept_the_typed_name() {
    let _icon = Icon::new(SemiIcon::SearchStroked);
    let _button = Button::new("ai").icon(SemiIcon::AIWand);
}

#[test]
fn archive_keeps_the_handle_cut_out_of_its_body() {
    let renderer = SvgRenderer::new(Arc::new(()));
    let image = renderer
        .render_single_frame(SemiIcon::Archive.svg(), 1.)
        .unwrap();
    let width = image.size(0).width.0 as usize;
    let (pixels, _) = image.as_bytes(0).unwrap().as_chunks::<4>();
    let middle = (width / 2) * width;
    assert_eq!(pixels[middle + width / 2][3], 0, "把手中间应当镂空");
    assert_eq!(pixels[middle + width / 4][3], 255, "收纳盒主体应当不透明");
}
