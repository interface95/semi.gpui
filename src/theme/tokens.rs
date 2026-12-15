//! 颜色的默认值由 GPUI Kit 解析。其它可选属性需要在亮暗切换时保持各自的取值。

use gpui_kit::component::{Theme, ThemeConfig};
use std::rc::Rc;

/// GPUI Kit 对空字段保留上一次的值。只有一侧指定了某项时，另一侧应还原到
/// 启用这对主题前的值。两侧都省略时仍由宿主控制，不复制或修改注册表中的配置。
pub(super) fn complete_pair(light: &mut Rc<ThemeConfig>, dark: &mut Rc<ThemeConfig>, host: &Theme) {
    macro_rules! complete {
        ($field:ident, $value:expr) => {
            if light.$field.is_some() != dark.$field.is_some() {
                let (missing, previous) = if light.$field.is_none() {
                    (&mut *light, &host.light_theme)
                } else {
                    (&mut *dark, &host.dark_theme)
                };
                // 重复启用时沿用该模式已补齐的值，避免从相反模式取到覆盖值。
                let saved = previous.$field.as_ref().filter(|_| previous.name == missing.name);
                Rc::make_mut(missing).$field = Some(saved.cloned().unwrap_or_else(|| $value));
            }
        };
    }

    complete!(radius, host.radius.into());
    complete!(radius_lg, host.radius_lg.into());
    complete!(window_radius, host.window_radius.into());
    complete!(shadow, host.shadow);
    complete!(font_size, host.font_size.into());
    complete!(font_family, host.font_family.clone());
    complete!(mono_font_size, host.mono_font_size.into());
    complete!(mono_font_family, host.mono_font_family.clone());
    complete!(highlight, host.highlight_theme.style.clone());
}
