// SPDX-License-Identifier: GPL-3.0-or-later
//! The question on Home when the launcher sits in a Larp folder it does not use.

use crate::ui::app::{App, Pick};
use eframe::egui::Ui;

pub fn offer(ui: &mut Ui, app: &mut App) {
    if app.running.is_some() || app.task.is_some() {
        return;
    }
    let Some(offer) = app.own_folder.offer.clone() else {
        return;
    };
    let larp = |version: &Option<String>| match version {
        Some(version) => format!("LARP {version}"),
        None => "LARP".to_owned(),
    };
    let (own, used) = (offer.root.display(), offer.used.display());
    let own_larp = larp(&offer.version);
    ui.label(if offer.used_build.is_some() {
        format!(
            "提示：此启动器自带 {own} 中的 {own_larp}，但按“开始游戏”会启动 {used} 中的 {}。",
            larp(&offer.used_version)
        )
    } else {
        format!("提示：{used} 中已没有 LARP。此启动器自带 {own} 中的 {own_larp}。")
    });
    ui.horizontal_wrapped(|ui| {
        if ui
            .button("使用启动器所在文件夹")
            .on_hover_text("你的设置会一并迁移，存档会另行询问")
            .clicked()
        {
            app.use_own_folder();
        }
        if offer.used_build.is_none() {
            if ui.button("选择其他 Larp 文件夹…").clicked() {
                app.pick_folder(Pick::LarpRoot);
            }
        } else if ui
            .button("保留当前使用的文件夹")
            .on_hover_text("之后可在“设置 → 游戏与文件夹”中更改")
            .clicked()
        {
            app.keep_larp_root();
        }
    });
    ui.add_space(8.0);
}
