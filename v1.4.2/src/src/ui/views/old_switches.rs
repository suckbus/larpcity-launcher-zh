// SPDX-License-Identifier: GPL-3.0-or-later
//! Home's line about the player's own switches that are older than the version in use.

use crate::ui::app::App;
use crate::ui::app::old_switches::{OldSwitches, names, switches};
use crate::ui::theme::Palette;
use crate::ui::widgets as w;
use eframe::egui::{self, RichText, Ui};

pub fn note(ui: &mut Ui, app: &mut App, p: &Palette) {
    if app.running.is_some() {
        return;
    }
    let muted = |text: String| RichText::new(text).color(p.text_muted);
    match app.old_switches.clone() {
        None => {}
        Some(OldSwitches::Set { version, switches: set, stay, script }) => {
            let files = names(set.iter().map(|s| s.file.as_path()));
            let id = egui::Id::new("old-switches-shown");
            let mut shown = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
            ui.horizontal_wrapped(|ui| {
                ui.label(muted(format!(
                    "注意：你的 {files} 设置了 {}（早于 LARP {version}）。如果游戏比之前运行得更差，请不带这些设置试玩一次。",
                    switches(set.len()),
                )));
                if w::text_button(ui, if shown { "隐藏它们" } else { "显示它们" }).clicked() {
                    shown = !shown;
                    ui.data_mut(|d| d.insert_temp(id, shown));
                }
                if set.iter().any(|s| !stay.contains(&s.file))
                    && w::text_button(ui, "不带这些设置启动")
                        .on_hover_text("启动游戏。这些设置行会保留，你可以在这里恢复它们。")
                        .clicked()
                {
                    app.play_without_old_switches();
                }
                if w::text_button(ui, "不再提示").clicked() {
                    app.old_switches_answered();
                }
            });
            if shown {
                for s in &set {
                    ui.label(RichText::new(format!("{} = {}", s.key, s.value)).monospace());
                }
                ui.label(muted(
                    "不计入：文件夹设置，以及你在设置页中设置的内容。它们保持不变。".to_owned(),
                ));
            }
            if !stay.is_empty() {
                ui.label(muted(format!(
                    "启动器保留 {} 不动，因为其他行可能依赖这些开关。修改该文件前，请检查它如何设置你的文件夹。",
                    names(stay.iter().map(|f| f.as_path()))
                )));
            }
            if script {
                ui.label(muted(
                    "还有一个 user.ps1。它是程序脚本，启动器不会检查其内容。如果想在不加载它的情况下测试，请将其重命名。".to_owned(),
                ));
            }
        }
        Some(OldSwitches::Aside(aside)) => {
            let confirmed = aside.iter().filter(|a| a.applied);
            let n: usize = confirmed.clone().map(|a| a.keys.len()).sum();
            let pending = aside.iter().any(|a| !a.applied);
            ui.horizontal_wrapped(|ui| {
                if n != 0 {
                    ui.label(muted(format!(
                        "注意：你的 {} 中有 {}被略过。所有内容都保留在 {} 中。",
                        names(confirmed.clone().map(|a| a.file.as_path())),
                        switches(n),
                        names(confirmed.map(|a| a.copy.as_path())),
                    )));
                    if w::text_button(ui, "恢复它们").clicked() {
                        app.put_old_switches_back();
                    }
                }
                if pending {
                    ui.label(muted(format!(
                        "启动器无法确认 {} 是否仍需要恢复，因此不会改动这些文件。请手动检查备份副本 {}。",
                        names(aside.iter().filter(|a| !a.applied).map(|a| a.file.as_path())),
                        names(aside.iter().filter(|a| !a.applied).map(|a| a.copy.as_path())),
                    )));
                }
                if w::text_button(ui, if pending { "保留副本并关闭提示" } else { "保持略过" })
                    .on_hover_text("保留的文件会继续保留")
                    .clicked()
                {
                    app.old_switches_answered();
                }
            });
        }
    }
}
