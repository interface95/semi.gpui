//! 从项目目录启动时展示公开主题；独立运行时从系统目录面板开始。
use super::{Gallery, demo_group};
use gpui_kit::*;
use gpui_semi::ManagedFileChooser;
use std::path::{Path, PathBuf};

#[cfg(test)]
#[path = "chooser/tests.rs"]
mod tests;

pub(super) struct Chooser(Entity<ManagedFileChooser>);

fn demo_folder(workspace: &Path) -> Option<PathBuf> {
    let folder = workspace.join("themes");
    if !workspace.join("Cargo.toml").is_file()
        || !workspace.join("examples/gallery/view/chooser.rs").is_file()
        || !folder
            .symlink_metadata()
            .is_ok_and(|metadata| metadata.is_dir())
        || !folder.join("semi.json").is_file()
    {
        return None;
    }
    Some(folder)
}

impl Chooser {
    pub(super) fn new(_: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let chooser = cx.new(|_| ManagedFileChooser::default());
        let initial = cx.background_spawn(async {
            std::env::current_dir()
                .ok()
                .and_then(|cwd| demo_folder(&cwd))
        });
        let weak = chooser.downgrade();
        cx.spawn(async move |_, cx| {
            if let Some(folder) = initial.await
                && let Some(chooser) = weak.upgrade()
            {
                chooser.update(cx, |chooser, cx| {
                    if chooser.directory().is_none() {
                        chooser.open_directory(folder, cx);
                    }
                });
            }
        })
        .detach();
        Self(chooser)
    }
}

impl Gallery {
    pub(super) fn render_chooser(&self, cx: &Context<Self>) -> Div {
        demo_group("选择本地文件", self.chooser.0.clone(), cx)
    }
}
