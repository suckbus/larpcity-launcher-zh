// SPDX-License-Identifier: GPL-3.0-or-later
//! The cache of an older version: the offer on Home and the row in Settings.

use crate::ui::app::{App, Pick};
use crate::ui::theme::Palette;
use crate::ui::widgets::{self as w, CONTROL_WIDTH};
use eframe::egui::{Key, Ui};

/// Shown while this Larp folder has no cache to speak of and an older one was found.
pub fn offer(ui: &mut Ui, app: &mut App) {
    if app.running.is_some() || app.task.is_some() {
        return;
    }
    let Some(found) = app.carry.offer.clone() else {
        return;
    };
    ui.label(format!(
        "提示：此版本启动时没有你已编译好的着色器，会导致卡顿。发现一份着色器缓存：{}。",
        found.name()
    ));
    ui.horizontal_wrapped(|ui| {
        if ui
            .button("复制旧着色器缓存…")
            .on_hover_text("会先显示其大小；你同意前不会复制任何内容")
            .clicked()
        {
            app.measure_cache(found);
        }
        if ui.button("选择其他文件夹…").clicked() {
            app.pick_folder(Pick::OldCache);
        }
        if w::text_button(ui, "不用了")
            .on_hover_text("“设置 → 游戏与文件夹”中仍可操作")
            .clicked()
        {
            app.decline_cache();
        }
    });
}

pub fn settings_row(ui: &mut Ui, app: &mut App, p: &Palette) {
    w::field(
        ui,
        p,
        "复制旧着色器缓存",
        "",
        "新版本放在新文件夹时使用：复制旧 Larp 文件夹中已编译的着色器，免得游戏重新编译。你会先看到大小，另一个文件夹不会被修改。",
        "",
        |ui, label| {
            ui.horizontal_wrapped(|ui| {
                let edit = ui
                    .add(
                        w::edit(&mut app.carry.input, CONTROL_WIDTH)
                            .hint_text(w::hint(p, "旧 Larp 文件夹，或其 cache 文件夹")),
                    )
                    .labelled_by(label);
                let entered = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if (ui.button("查找缓存").clicked() || entered)
                    && !app.carry.input.trim().is_empty()
                {
                    let dir = app.carry.input.clone();
                    app.look_for_cache_in(&dir);
                }
                if ui.button("选择旧文件夹…").clicked() {
                    app.pick_folder(Pick::OldCache);
                }
            });
        },
    );
}
