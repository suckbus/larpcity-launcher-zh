// SPDX-License-Identifier: GPL-3.0-or-later
//! The "Disk space" row in Settings: what the folders that grow take, and a button for
//! what is left over in them, and one for what the graphics driver keeps by itself.

use crate::core::timefmt;
use crate::ui::app::{App, Confirm};
use crate::ui::theme::Palette;
use crate::ui::widgets as w;
use eframe::egui::{self, Ui};

pub fn settings_row(ui: &mut Ui, app: &mut App, p: &Palette) {
    w::field(
        ui,
        p,
        "磁盘空间",
        "",
        "LARP 和启动器在此电脑上占用的空间。残留内容是旧显卡驱动和旧版本编译的着色器。如果手动清理更多缓存，下次启动会和首次启动一样慢。",
        "",
        |ui, _| {
            match app.disk.usage.clone() {
                None => {
                    w::muted(ui, p, if app.running.is_some() || app.task.is_some() {
                        "游戏或当前任务结束后再统计。"
                    } else {
                        "正在统计…"
                    });
                }
                Some(usage) => {
                    for line in &usage.lines {
                        let least = if line.size.at_least { "至少 " } else { "" };
                        ui.label(format!("{}：{least}{}", line.name, timefmt::size(line.size.bytes)));
                    }
                    for store in &usage.stores {
                        ui.label(format!("{}: {}", store.driver.line(), timefmt::size(store.bytes)));
                    }
                    if app.disk.counting() {
                        w::muted(ui, p, "正在重新统计…");
                    }
                    let why = app.cannot_clear();
                    let found = usage.leftovers;
                    if found.folders == 0 {
                        w::muted(ui, p, "没有旧驱动或旧版本遗留的内容。");
                    } else {
                        let button = egui::Button::new(format!(
                            "清理 {} 的残留内容…",
                            timefmt::size(found.bytes)
                        ));
                        if ui
                            .add_enabled(why.is_none(), button)
                            .on_hover_text("操作前会先询问")
                            .on_disabled_hover_text(why.unwrap_or_default())
                            .clicked()
                        {
                            app.confirm = Some(Confirm::ClearLeftovers(found));
                        }
                    }
                    if !usage.stores.is_empty()
                        && ui
                            .add_enabled(why.is_none(), egui::Button::new("清空显卡驱动的存储…"))
                            .on_hover_text("操作前会先询问")
                            .on_disabled_hover_text(why.unwrap_or_default())
                            .clicked()
                    {
                        app.confirm = Some(Confirm::EmptyDriverStores(usage.stores));
                    }
                }
            }
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(!app.disk.counting(), egui::Button::new("重新统计"))
                    .clicked()
                {
                    app.count_disk();
                }
                if ui.button("打开缓存文件夹").clicked() {
                    let dir = app.places().cache;
                    app.open_folder(&dir);
                }
            });
        },
    );
}
