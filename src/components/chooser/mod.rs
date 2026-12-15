//! 在应用内浏览所选目录。只在后台查询目录项和文件类型，忽略符号链接与特殊文件。
//! 打开子目录前重新核对其解析路径。路径检查与读取并非原子操作，不能用作文件访问权限边界。
//! 宿主订阅 [`FileChooserEvent`] 获取确认结果。使用前仍需验证路径并处理 I/O 错误。
//!
//! ```no_run
//! use gpui_kit::{App, AppContext, Entity};
//! use gpui_semi::ManagedFileChooser;
//! use std::path::PathBuf;
//!
//! fn browse(folder: PathBuf, cx: &mut App) -> Entity<ManagedFileChooser> {
//!     cx.new(|cx| ManagedFileChooser::new(folder, cx))
//! }
//! ```

use crate::{ButtonKind, SemanticColor, SemiButton as _, SemiTag};
use gpui_kit::{
    assets::IconName,
    base::TestSupportExt as _,
    component::{
        ActiveTheme as _, Disableable as _, Icon, Selectable as _, Sizable as _, button::Button,
        h_flex, v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use std::{
    fs, io,
    ops::Range,
    path::{Path, PathBuf},
};

#[cfg(test)]
mod tests;

/// 确认时提交完整路径。清空已选择项时会单独通知宿主。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FileChooserEvent {
    Confirmed(Vec<PathBuf>),
    Cleared,
}

struct Entry {
    path: PathBuf,
    directory: bool,
}

fn scan(folder: &Path) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_file() || kind.is_dir() {
            entries.push(Entry {
                path: entry.path(),
                directory: kind.is_dir(),
            });
        }
    }
    entries.sort_unstable_by(|a, b| {
        b.directory
            .cmp(&a.directory)
            .then_with(|| a.path.cmp(&b.path))
    });
    Ok(entries)
}

fn display_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .replace(char::is_control, " ")
}

// 保留开头和扩展名，防止长路径把小窗口中的移除按钮挤到面板外。
fn short_label(path: &Path) -> String {
    let full = path.to_string_lossy().replace(char::is_control, " ");
    let length = full.chars().count();
    if length <= 22 {
        return full;
    }
    full.chars()
        .take(11)
        .chain(['…'])
        .chain(full.chars().skip(length - 10))
        .collect()
}

/// 选择一个浏览根目录，再在当前目录及其子目录中勾选文件。切换根目录成功后重置选择。
#[derive(Default)]
pub struct ManagedFileChooser {
    root: PathBuf,
    current: PathBuf,
    entries: Vec<Entry>,
    scroll: UniformListScrollHandle,
    selected: Vec<PathBuf>,
    busy: bool,
    confirmed: bool,
    error: Option<&'static str>,
}

impl EventEmitter<FileChooserEvent> for ManagedFileChooser {}

impl ManagedFileChooser {
    /// 以空状态显示系统目录选择按钮可使用 `ManagedFileChooser::default()`。
    pub fn new(folder: impl Into<PathBuf>, cx: &mut Context<Self>) -> Self {
        let mut chooser = Self::default();
        chooser.open_directory(folder, cx);
        chooser
    }

    pub fn selected(&self) -> &[PathBuf] {
        &self.selected
    }

    pub fn directory(&self) -> Option<&Path> {
        (!self.current.as_os_str().is_empty()).then_some(&self.current)
    }

    /// 正在选择或读取目录时忽略重复请求。
    pub fn open_directory(&mut self, folder: impl Into<PathBuf>, cx: &mut Context<Self>) {
        if !self.busy {
            self.load(folder.into(), true, cx);
        }
    }

    fn load(&mut self, folder: PathBuf, new_root: bool, cx: &mut Context<Self>) {
        self.busy = true;
        self.error = None;
        let root = self.root.clone();
        let task = cx.background_spawn(async move {
            let resolved = folder.canonicalize()?;
            // 从列表打开的目录由规范化的根路径生成，重新解析后不应跳到其他位置。
            if !new_root && (resolved != folder || !resolved.starts_with(&root)) {
                return Err(io::Error::from(io::ErrorKind::PermissionDenied));
            }
            let entries = scan(&resolved)?;
            Ok((resolved, entries))
        });
        cx.spawn(async move |view, cx| {
            let result = task.await;
            if let Some(view) = view.upgrade() {
                view.update(cx, |state, cx| {
                    state.busy = false;
                    match result {
                        Ok((folder, entries)) => {
                            if new_root {
                                state.root = folder.clone();
                                state.clear(cx);
                            }
                            state.current = folder;
                            state.entries = entries;
                            state.scroll = UniformListScrollHandle::default();
                        }
                        Err(err) => {
                            state.error = Some(match err.kind() {
                                io::ErrorKind::PermissionDenied => {
                                    "无权读取这个文件夹，请选择可访问的目录。"
                                }
                                io::ErrorKind::NotFound => "找不到这个文件夹，请重新选择。",
                                _ => "无法读取这个文件夹，请选择其他目录。",
                            })
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
        cx.notify();
    }

    /// 取消系统面板不会改变已打开的目录与勾选结果。
    pub fn prompt(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        let result = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("浏览文件夹".into()),
        });
        cx.spawn(async move |view, cx| {
            let response = result.await;
            if let Some(view) = view.upgrade() {
                view.update(cx, |state, cx| {
                    state.busy = false;
                    match response {
                        Ok(Ok(Some(paths))) => {
                            if let Some(folder) = paths.into_iter().next() {
                                state.open_directory(folder, cx);
                            }
                        }
                        Ok(Ok(None)) => {}
                        _ => state.error = Some("无法打开文件夹选择面板，请重试。"),
                    }
                    cx.notify();
                });
            }
        })
        .detach();
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        if !self.selected.is_empty() {
            self.selected.clear();
            self.confirmed = false;
            cx.emit(FileChooserEvent::Cleared);
            cx.notify();
        }
    }

    pub fn confirm(&mut self, cx: &mut Context<Self>) {
        if !self.busy && !self.selected.is_empty() {
            self.confirmed = true;
            cx.emit(FileChooserEvent::Confirmed(self.selected.clone()));
            cx.notify();
        }
    }

    fn entry(&self, index: usize, cx: &Context<Self>) -> impl IntoElement {
        let item = &self.entries[index];
        let label = display_name(&item.path);
        let selected = self.selected.contains(&item.path);
        let icon = if item.directory {
            IconName::Folder
        } else if selected {
            IconName::SquareCheck
        } else {
            IconName::Square
        };
        let path = item.path.clone();
        let folder = item.directory;
        Button::new(("file-entry", index))
            .borderless(
                if selected {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Tertiary
                },
                cx,
            )
            .w_full()
            .h(px(36.))
            .disabled(self.busy)
            .selected(selected)
            .when(!folder, |row| row.aria_selected(selected))
            .accessibility_label(label.clone())
            .tooltip(label.clone())
            .child(
                h_flex()
                    .gap_2()
                    .w_full()
                    .child(Icon::new(icon).small().text_color(if folder || selected {
                        cx.theme().primary
                    } else {
                        cx.theme().muted_foreground
                    }))
                    .child(div().min_w_0().flex_1().text_ellipsis().child(label))
                    .when(folder, |row| {
                        row.child(Icon::new(IconName::ChevronRight).small())
                    }),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.busy {
                    return;
                }
                if folder {
                    this.load(path.clone(), false, cx);
                    return;
                }
                if let Some(index) = this.selected.iter().position(|item| *item == path) {
                    this.selected.remove(index);
                } else {
                    this.selected.push(path.clone());
                }
                this.confirmed = false;
                cx.notify();
            }))
    }

    fn path_bar(&self, cx: &Context<Self>) -> Div {
        let path = self
            .directory()
            .map(|path| {
                let part = path.strip_prefix(&self.root).unwrap_or(path);
                Path::new(&display_name(&self.root))
                    .join(part)
                    .to_string_lossy()
                    .replace(char::is_control, " ")
            })
            .unwrap_or_else(|| "选择一个文件夹".to_owned());
        h_flex()
            .gap_2()
            .w_full()
            .child(
                Button::new("folder-back")
                    .small()
                    .borderless(ButtonKind::Tertiary, cx)
                    .accessibility_label("返回上一级")
                    .tooltip("返回上一级")
                    .icon(IconName::ArrowUp)
                    .disabled(self.busy || self.current == self.root)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(parent) = this
                            .current
                            .parent()
                            .filter(|path| path.starts_with(&this.root))
                        {
                            this.load(parent.to_path_buf(), false, cx);
                        }
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_ellipsis()
                    .font_weight(crate::styles::EMPHASIS)
                    .child(path),
            )
            .child(
                Button::new("choose-folder")
                    .light(ButtonKind::Primary, cx)
                    .label("选择文件夹")
                    .icon(IconName::FolderOpen)
                    .disabled(self.busy)
                    .on_click(cx.listener(|this, _, _, cx| this.prompt(cx))),
            )
    }

    fn body(&self, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let mut body = div()
            .w_full()
            .h(px(170.))
            .rounded(theme.radius_lg)
            .border_1()
            .border_color(theme.border)
            .p_1()
            .overflow_hidden();
        if self.busy || self.entries.is_empty() {
            let hint = if self.busy {
                "正在打开文件夹…"
            } else if self.directory().is_none() {
                "尚未打开文件夹"
            } else {
                "此目录中没有可选文件或子文件夹"
            };
            body = body.child(
                h_flex()
                    .size_full()
                    .justify_center()
                    .text_color(theme.muted_foreground)
                    .child(hint),
            );
        } else {
            body = body.child(
                uniform_list(
                    "file-items",
                    self.entries.len(),
                    cx.processor(|this, range: Range<usize>, _, cx| {
                        range
                            .map(|index| this.entry(index, cx).into_any_element())
                            .collect()
                    }),
                )
                .track_scroll(&self.scroll)
                .size_full(),
            );
        }
        body
    }

    fn footer(&self, cx: &Context<Self>) -> Div {
        let names = self
            .selected
            .iter()
            .map(|path| display_name(path))
            .collect::<Vec<_>>()
            .join("、");
        let label = if self.selected.is_empty() {
            "请选择需要的文件".to_owned()
        } else {
            format!(
                "{} {} 项 · {names}",
                if self.confirmed {
                    "已确认"
                } else {
                    "已选择"
                },
                self.selected.len()
            )
        };
        h_flex()
            .gap_2()
            .w_full()
            .child(
                div()
                    .id("file-result")
                    .test_support()
                    .role(Role::Status)
                    .aria_label(label.clone())
                    .min_w_0()
                    .flex_1()
                    .text_ellipsis()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(label),
            )
            .child(
                Button::new("clear-files")
                    .borderless(ButtonKind::Tertiary, cx)
                    .label("清空")
                    .disabled(self.selected.is_empty())
                    .on_click(cx.listener(|this, _, _, cx| this.clear(cx))),
            )
            .child(
                Button::new("choose-files")
                    .solid(ButtonKind::Primary, cx)
                    .label("确认选择")
                    .disabled(self.busy || self.selected.is_empty())
                    .on_click(cx.listener(|this, _, _, cx| this.confirm(cx))),
            )
    }
}

impl Render for ManagedFileChooser {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap_3()
            .child(self.path_bar(cx))
            .when_some(self.error, |panel, message| {
                panel.child(
                    div()
                        .id("chooser-error")
                        .test_support()
                        .role(Role::Alert)
                        .aria_label(message)
                        .text_color(cx.theme().danger)
                        .child(message),
                )
            })
            .child(self.body(cx))
            .when(!self.selected.is_empty(), |panel| {
                panel.child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .flex_wrap()
                        .id("selected-files")
                        .max_h(px(96.))
                        .overflow_y_scroll()
                        .children(self.selected.iter().enumerate().map(|(idx, path)| {
                            let display =
                                short_label(path.strip_prefix(&self.root).unwrap_or(path));
                            SemiTag::new(display)
                                .color(SemanticColor::Primary)
                                .closable(
                                    ("remove-file", idx),
                                    cx.listener(move |this, _, _, cx| {
                                        this.selected.remove(idx);
                                        this.confirmed = false;
                                        cx.notify();
                                    }),
                                    cx,
                                )
                        })),
                )
            })
            .child(self.footer(cx))
    }
}
