// SPDX-License-Identifier: GPL-3.0-or-later
//! The "Check game files" row in Settings and its result, file by file.

use crate::core::timefmt;
use crate::ui::app::App;
use crate::ui::theme::{self, Palette};
use crate::ui::widgets as w;
use eframe::egui::{self, RichText, Ui};
use larp_archives::{LIMITS, Mode, QUICK_LIMITS};

pub fn settings_row(ui: &mut Ui, app: &mut App, p: &Palette) {
    w::field(
        ui,
        p,
        "游戏文件",
        "",
        "检查因复制中断而缺失、截断或部分为空的 .rpf 文件，以及缺失的 MicrosoftGame.config；出现这些问题时游戏会崩溃。仅读取文件，不会修改。",
        "",
        |ui, _| {
            let mut mode = None;
            ui.add_enabled_ui(app.task.is_none() && app.running.is_none(), |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button("检查游戏文件")
                        .on_hover_text("读取每个文件的采样；在 SSD 上只需几秒")
                        .clicked()
                    {
                        mode = Some(Mode::Quick);
                    }
                    if ui
                        .button("检查每个字节（较慢）")
                        .on_hover_text("完整读取所有文件，需要几分钟；可随时取消")
                        .clicked()
                    {
                        mode = Some(Mode::Full);
                    }
                });
            });
            if let Some(mode) = mode {
                app.check_files(mode);
            }
        },
    );
    result(ui, app, p);
}

fn result(ui: &mut Ui, app: &App, p: &Palette) {
    // The result of another folder says nothing about this one.
    let Some(checked) = app
        .checked
        .as_ref()
        .filter(|c| app.game.as_ref().is_some_and(|g| g.dir == c.folder))
    else {
        return;
    };
    let files = &checked.report.files;
    let problems = checked.report.problems().count();
    ui.label(theme::strong(if problems == 0 {
        format!("完成：已检查 {} 个文件，未发现损坏。", files.len())
    } else {
        format!("问题：{problems} 个（共 {} 个）文件存在问题。", files.len())
    }));
    for file in checked.report.problems() {
        ui.label(
            RichText::new(format!("问题：{}：{}", file.name, file.verdict.text()))
                .color(p.danger),
        );
        ui.label(file.verdict.advice());
    }
    egui::CollapsingHeader::new("已检查所有文件")
        .id_salt("files-checked")
        .show(ui, |ui| {
            for file in files {
                ui.label(format!(
                    "{} ({}): {}",
                    file.name,
                    timefmt::size(file.size),
                    file.verdict.text()
                ));
            }
        });
    w::muted(ui, p, LIMITS);
    if checked.report.mode == Mode::Quick {
        w::muted(ui, p, QUICK_LIMITS);
    }
    ui.add_space(8.0);
}
