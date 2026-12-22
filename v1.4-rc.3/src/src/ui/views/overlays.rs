// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ctrl+K search and the "are you sure" dialog.

use crate::core::search;
use crate::ui::app::{App, Confirm};
use crate::ui::theme::{self, Palette};
use crate::ui::widgets as w;
use eframe::egui::{self, Key};

pub fn search(ctx: &egui::Context, app: &mut App, p: &Palette) {
    if !app.search_open {
        return;
    }
    let entries = app.search_entries();
    let hits = search::search(&entries, &app.search_query, 9);
    let mut run = None;
    let modal = egui::Modal::new(egui::Id::new("search")).show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 64.0).min(560.0));
        ui.spacing_mut().item_spacing.y = 8.0;
        let l = ui.label(theme::strong("搜索启动器"));
        let edit = ui
            .add(
                w::edit(&mut app.search_query, f32::INFINITY)
                    .hint_text("输入页面、操作或设置名称"),
            )
            .labelled_by(l.id);
        if app.focus_search {
            edit.request_focus();
            app.focus_search = false;
        }
        if edit.changed() {
            app.search_selected = 0;
        }
        let (down, up, enter) = ui.input(|i| {
            (
                i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::ArrowUp),
                i.key_pressed(Key::Enter),
            )
        });
        if down {
            app.search_selected = (app.search_selected + 1).min(hits.len().saturating_sub(1));
        }
        if up {
            app.search_selected = app.search_selected.saturating_sub(1);
        }
        ui.add_space(4.0);
        if hits.is_empty() {
            w::muted(ui, p, "没有匹配项。");
        }
        ui.spacing_mut().item_spacing.y = 2.0;
        for (i, hit) in hits.iter().enumerate() {
            let selected = i == app.search_selected;
            if w::search_row(ui, p, selected, &hit.title, &hit.hint).clicked()
                || (selected && enter)
            {
                run = Some(hit.action.clone());
            }
        }
        ui.add_space(4.0);
        w::muted(ui, p, "上下方向键选择，回车打开，Esc 关闭");
    });
    if let Some(action) = run {
        app.search_open = false;
        app.run_action(action);
    } else if modal.should_close() {
        app.search_open = false;
    }
}

pub fn confirm(ctx: &egui::Context, app: &mut App, p: &Palette) {
    let Some(what) = app.confirm.clone() else {
        return;
    };
    let (title, body, yes) = match &what {
        Confirm::RestoreSaves(path) => (
            "恢复此备份？",
            format!(
                "会先备份当前存档，然后用 {} 替换。",
                path.file_name().unwrap_or_default().to_string_lossy()
            ),
            "恢复",
        ),
        Confirm::Rollback => (
            "回退到上一个版本？",
            "将还原上次更新替换的程序文件。存档、缓存和你的设置不受影响。".to_owned(),
            "回退",
        ),
        Confirm::ResetSettings => (
            "重置 LARP 设置？",
            "本页所有设置都会恢复为 LARP 默认值。user.env、options.ini 和 controls.ini 中的其他行会保留。".to_owned(),
            "重置",
        ),
    };
    let mut choice = None;
    let modal = egui::Modal::new(egui::Id::new("confirm")).show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 64.0).min(440.0));
        ui.label(theme::heavy(title).size(20.0));
        ui.label(body);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("取消").clicked() {
                choice = Some(false);
            }
            if w::primary(ui, p, yes).clicked() {
                choice = Some(true);
            }
        });
    });
    match choice {
        Some(true) => {
            app.confirm = None;
            app.confirmed(what);
        }
        Some(false) => app.confirm = None,
        None if modal.should_close() => app.confirm = None,
        None => {}
    }
}
