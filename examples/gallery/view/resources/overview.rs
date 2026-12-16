//! 概览中的控件独立于各演示页，切换页面时保留操作结果。
use super::{Gallery, Page};
use crate::view::navigation::{SECTIONS, search_shortcut};
use gpui_kit::component::{
    ActiveTheme as _, Icon, Sizable as _, StyledExt as _,
    button::Button,
    calendar::CalendarState,
    checkbox::Checkbox,
    clipboard::Clipboard,
    h_flex,
    input::{Input, InputState},
    kbd::Kbd,
    progress::ProgressCircle,
    slider::{SliderEvent, SliderState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{
    ButtonKind, Filled, ProgressKind, ProgressLabel, SemiButton as _, SemiCalendar, SemiIcon,
    SemiProgress, SemiSlider, ToggleSwitch,
};
use jiff::ZonedDateTime;

const TONES: [(ButtonKind, ProgressKind, &str); 6] = [
    (ButtonKind::Primary, ProgressKind::Primary, "Primary"),
    (ButtonKind::Secondary, ProgressKind::Secondary, "Secondary"),
    (ButtonKind::Tertiary, ProgressKind::Tertiary, "Tertiary"),
    (ButtonKind::Success, ProgressKind::Success, "Success"),
    (ButtonKind::Warning, ProgressKind::Warning, "Warning"),
    (ButtonKind::Danger, ProgressKind::Danger, "Danger"),
];

pub(super) struct Playground {
    calendar: Entity<CalendarState>,
    domain: Entity<InputState>,
    progress: Entity<SliderState>,
    tone: ProgressKind,
    loading: bool,
    platforms: [bool; 3],
    _change: Subscription,
}

impl Playground {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let progress = cx.new(|_| SliderState::new().step(10.).default_value(60.));
        let change = cx.subscribe(&progress, |_, _, event: &SliderEvent, cx| {
            if let SliderEvent::Change(_) = event {
                cx.notify();
            }
        });
        Self {
            calendar: cx.new(|cx| {
                let mut state = CalendarState::new(window, cx);
                state.set_date(ZonedDateTime::now().date(), window, cx);
                state
            }),
            domain: cx.new(|cx| InputState::new(window, cx).placeholder("example")),
            progress,
            tone: ProgressKind::Primary,
            loading: false,
            platforms: [true; 3],
            _change: change,
        }
    }

    fn controls(&self, cx: &Context<Self>) -> Div {
        let value = self.progress.read(cx).value().start();
        let muted = cx.theme().muted_foreground;
        let domain = Input::new(&self.domain)
            .id("overview-domain")
            .aria_label("示例域名")
            .prefix(div().text_color(muted).child("https://"))
            .suffix(div().text_color(muted).child(".com"));
        let platforms = ["Windows", "macOS", "Linux"]
            .into_iter()
            .enumerate()
            .map(|(i, name)| {
                Checkbox::new(("overview-platform", i))
                    .label(name)
                    .checked(self.platforms[i])
                    .on_change(cx.listener(move |this, value: &bool, _, cx| {
                        this.platforms[i] = *value;
                        cx.notify();
                    }))
            });
        let loading = ToggleSwitch::new("overview-loading")
            .checked(self.loading)
            .label("加载中")
            .on_change(cx.listener(|this, value: &bool, _, cx| {
                this.loading = *value;
                cx.notify();
            }));
        let ring = ProgressCircle::new("overview-ring")
            .accessibility_label("环形进度")
            .size(px(80.))
            .color(self.tone.color(cx.theme()))
            .value(value)
            .loading(self.loading)
            .when(!self.loading, |ring| {
                ring.child(div().font_semibold().child(format!("{value:.0}%")))
            });
        let bar = SemiProgress::new("overview-bar")
            .accessibility_label("线形进度")
            .kind(self.tone)
            .value(value)
            .loading(self.loading)
            .label(ProgressLabel::Right);
        v_flex()
            .w(px(300.))
            .gap_5()
            .child(Filled::new(domain))
            .child(h_flex().justify_between().children(platforms))
            .child(h_flex().justify_between().child("进度演示").child(loading))
            .child(SemiSlider::new(&self.progress).accessibility_label("概览进度"))
            .child(
                h_flex()
                    .gap_5()
                    .child(div().flex_1().min_w_0().child(bar))
                    .child(ring),
            )
    }
}

impl Render for Playground {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tones = v_flex()
            .w(px(104.))
            .gap_4()
            .children(
                TONES
                    .into_iter()
                    .enumerate()
                    .map(|(i, (kind, tone, name))| {
                        Button::new(("overview-tone", i))
                            .solid(kind, cx)
                            .toggled(self.tone == tone)
                            .w_full()
                            .label(name)
                            .tooltip(format!("将进度颜色切换为 {name}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.tone = tone;
                                cx.notify();
                            }))
                    }),
            );
        h_flex()
            .w_full()
            .flex_wrap()
            .justify_center()
            .gap_6()
            .child(tones)
            .child(SemiCalendar::new(&self.calendar))
            .child(self.controls(cx))
    }
}

impl Gallery {
    pub(in crate::view) fn render_overview(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let preview = self
            .resources
            .playground
            .get_or_insert_with(|| cx.new(|cx| Playground::new(window, cx)))
            .clone();
        let t = cx.theme();
        let total: usize = SECTIONS.iter().map(|(_, _, pages)| pages.len()).sum();
        let link = |page: Page, quick: bool| {
            let (name, key, icon) = page.details();
            Button::new((if quick { "jump" } else { "directory" }, page as usize))
                .when_else(
                    quick,
                    |button| button.light(ButtonKind::Primary, cx),
                    |button| button.borderless(ButtonKind::Tertiary, cx),
                )
                .label(if self.english_menu { key } else { name })
                .tooltip(key)
                .icon(icon)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.page = page;
                    if let Some(index) = SECTIONS
                        .iter()
                        .position(|(_, _, pages)| pages.contains(&page))
                    {
                        this.collapsed_sections[index] = false;
                    }
                    this.menu_search
                        .update(cx, |s, cx| s.set_value("", window, cx));
                    this.reveal_menu_selection(cx);
                    this.menu_focus.focus(window, cx);
                    cx.notify();
                }))
        };
        let intro =
            v_flex()
                .items_center()
                .gap_3()
                .child(
                    h_flex()
                        .gap_5()
                        .child(Icon::new(SemiIcon::SemiLogo).with_size(px(32.)))
                        .child(
                            Icon::new(SemiIcon::Plus)
                                .with_size(px(12.))
                                .text_color(t.muted_foreground),
                        )
                        .child(
                            Icon::new(SemiIcon::Layers)
                                .with_size(px(32.))
                                .text_color(t.primary),
                        ),
                )
                .child(
                    div()
                        .text_size(px(32.))
                        .line_height(px(40.))
                        .font_semibold()
                        .child("Semi.GPUI"),
                )
                .child(
                    div()
                        .text_color(t.muted_foreground)
                        .text_center()
                        .child(format!(
                            "为 GPUI Kit 提供 Semi 风格的主题与控件，内置 {} 个矢量图标。",
                            SemiIcon::ALL.len()
                        )),
                )
                .child(h_flex().gap_3().children(
                    [Page::Palette, Page::Icon, Page::Button].map(|page| link(page, true)),
                ));
        let directory = v_flex()
            .gap_3()
            .child(
                h_flex()
                    .justify_between()
                    .child(div().text_lg().font_semibold().child("组件目录"))
                    .child(div().text_color(t.muted_foreground).child(format!(
                        "{total} 个页面 · {} 搜索",
                        Kbd::format(&search_shortcut(cx))
                    ))),
            )
            .children(SECTIONS.iter().map(|&(name, english, pages)| {
                h_flex()
                    .items_start()
                    .gap_3()
                    .border_t_1()
                    .border_color(t.border)
                    .pt_3()
                    .child(
                        div()
                            .w(px(112.))
                            .py_1()
                            .font_semibold()
                            .child(if self.english_menu { english } else { name }),
                    )
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .flex_wrap()
                            .gap_1()
                            .children(pages.iter().map(|&page| link(page, false))),
                    )
            }));
        v_flex().w_full().items_center().px_3().py_6().child(
            v_flex()
                .w_full()
                .max_w(px(872.))
                .gap_8()
                .child(intro)
                .child(preview)
                .child(getting_started(cx))
                .child(directory),
        )
    }
}

fn getting_started(cx: &App) -> Div {
    let source = concat!(
        "gpui-semi = { git = \"",
        env!("CARGO_PKG_REPOSITORY"),
        "\" }"
    );
    v_flex()
        .gap_3()
        .child(div().text_lg().font_semibold().child("快速接入"))
        .children(
            [
                ("Cargo.toml", source),
                ("在 gpui_kit::init(cx) 后调用", "gpui_semi::init(cx);"),
            ]
            .map(|(label, code)| {
                v_flex()
                    .gap_1()
                    .child(div().text_color(cx.theme().muted_foreground).child(label))
                    .child(
                        h_flex()
                            .gap_2()
                            .px_3()
                            .py_2()
                            .rounded(cx.theme().radius_lg)
                            .bg(cx.theme().secondary)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .font_family(cx.theme().mono_font_family.clone())
                                    .text_sm()
                                    .child(code),
                            )
                            .child(
                                Clipboard::new(label)
                                    .small()
                                    .value(code)
                                    .accessibility_label(format!("复制 {label}")),
                            ),
                    )
            }),
        )
}
