// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ctrl+K search, the "are you sure" dialog and the questions of the save sync.

use crate::core::saves::Before;
use crate::core::savesync::Choice;
use crate::core::search;
use crate::core::timefmt;
use crate::ui::app::sync::Dialog;
use crate::ui::app::{App, Confirm};
use crate::ui::theme::{self, Palette};
use crate::ui::widgets as w;
use eframe::egui::{self, Key, WidgetInfo, WidgetType};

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
                    .hint_text(w::hint(p, "输入页面、操作或设置名称")),
            )
            .labelled_by(l.id);
        let reopened = app.focus_search;
        if app.focus_search {
            edit.request_focus();
            app.focus_search = false;
        }
        let reset_scroll = reopened || edit.changed();
        if reset_scroll {
            app.search_selected = 0;
        }
        let (down, up, enter) = ui.input(|i| {
            (
                i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::ArrowUp),
                i.key_pressed(Key::Enter),
            )
        });
        let moved = down || up;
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
        let max_hits_height = (ctx.content_rect().height() - 180.0).max(80.0);
        let mut area = w::scroll()
            .id_salt("search-hits")
            .auto_shrink([false, true])
            .max_height(max_hits_height);
        if reset_scroll {
            area = area.vertical_scroll_offset(0.0);
        }
        let list = area.show(ui, |ui| {
            for (i, hit) in hits.iter().enumerate() {
                let selected = i == app.search_selected;
                let row = w::search_row(ui, p, selected, &hit.title, &hit.hint);
                if reset_scroll && selected {
                    // Clear any in-flight scroll animation targeting a previous bottom row.
                    row.scroll_to_me_animation(
                        Some(egui::Align::TOP),
                        egui::style::ScrollAnimation::none(),
                    );
                } else if moved && selected {
                    row.scroll_to_me(None);
                }
                if row.clicked() || (selected && enter) {
                    run = Some(hit.action.clone());
                }
            }
        });
        w::scroll_bar(ui, p, &list, "搜索结果滚动条");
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
        Confirm::CarryCache(plan) => (
            "复制此着色器缓存？",
            crate::ui::app::carry::question(plan),
            "复制",
        ),
        Confirm::ClearLeftovers(found) => (
            "清理残留内容？",
            crate::ui::app::disk::question(found),
            "清理",
        ),
        Confirm::EmptyDriverStores(found) => (
            "清空显卡驱动的着色器存储？",
            crate::ui::app::disk::store_question(found),
            "清空",
        ),
        Confirm::BringInSaves(found) => (
            "导入这些存档？",
            format!(
                "在 {} 中找到：{} 个文件，{}，最后保存于 {}。\n将复制到 {}。如果已有存档，会先备份再替换。来源文件夹不会被修改。",
                found.folder.display(),
                found.files,
                timefmt::size(found.bytes),
                timefmt::date_time(found.newest_unix),
                app.saves_folder().display()
            ),
            "复制",
        ),
        Confirm::Rollback => (
            "回退到上一个版本？",
            "将还原上次更新替换的程序文件。存档、缓存和你的设置不受影响。".to_owned(),
            "回退",
        ),
        Confirm::ResetSettings => (
            "重置 LARP 设置？",
            "本页所有设置都会恢复为 LARP 默认值。这些设置在 F10 菜单中的对应值也会还原。文件中的其他内容都会保留。".to_owned(),
            "重置",
        ),
        Confirm::PutSettingsBack => (
            "也一并切回另一种主机配置？",
            "推荐设置更改了主机配置，而你已有存档。两种主机配置不会共享全部数据。如果继续，主机配置会随其他设置一并恢复。".to_owned(),
            "全部还原",
        ),
    };
    let mut choice = None;
    let modal = egui::Modal::new(egui::Id::new("confirm")).show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 64.0).min(440.0));
        ui.label(theme::heavy(title).size(20.0));
        let max_body_height = (ctx.content_rect().height() - 180.0).max(60.0);
        let body_area = w::scroll()
            .id_salt("confirm-body")
            .auto_shrink([false, true])
            .max_height(max_body_height)
            .show(ui, |ui| {
                ui.label(body);
            });
        w::scroll_bar(ui, p, &body_area, "对话框滚动条");
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if in_reach(ui.button("取消")) {
                choice = Some(false);
            }
            if in_reach(w::primary(ui, p, yes)) {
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

/// What the save sync cannot settle by itself: which of two versions to go on with,
/// and whether to start before the newest saves have arrived.
pub fn save_sync(ctx: &egui::Context, app: &mut App, p: &Palette) {
    match app.sync.dialog.clone() {
        Some(Dialog::Choose { starting }) => choose_saves(ctx, app, p, starting),
        Some(Dialog::Arriving(why)) => saves_arriving(ctx, app, p, &why),
        None => {}
    }
}

/// The content of a dialog, scrolled where the window is too small for it: with large
/// text every answer must still be in reach.
pub(super) fn in_window(ctx: &egui::Context, ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let room = (ctx.content_rect().height() - 96.0).max(80.0);
    // Without the lower limit the area stays as small as the dialog's first frame.
    egui::ScrollArea::vertical()
        .min_scrolled_height(room)
        .max_height(room)
        .show(ui, add);
}

/// Whether an answer was chosen. One that Tab reaches is scrolled into view.
pub(super) fn in_reach(answer: egui::Response) -> bool {
    if answer.gained_focus() {
        answer.scroll_to_me(None);
    }
    answer.clicked()
}

fn choose_saves(ctx: &egui::Context, app: &mut App, p: &Palette, starting: bool) {
    let Some(question) = app.sync.question.clone() else {
        app.sync.dialog = None;
        return;
    };
    let mut choice = None;
    let mut later = false;
    let modal = egui::Modal::new(egui::Id::new("choose-saves")).show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 64.0).min(520.0));
        in_window(ctx, ui, |ui| {
            ui.label(theme::heavy("你想继续使用哪份存档？").size(20.0));
            ui.label(app.sync.status.text.as_str());
            for side in &question.sides {
                w::card(ui, p, |ui| {
                    let row = egui::vec2(ui.available_width(), 44.0);
                    let sides = egui::Layout::right_to_left(egui::Align::Center);
                    ui.allocate_ui_with_layout(row, sides, |ui| {
                        let resp = ui.button("使用这份");
                        let (name, when) = match &side.id {
                            None => (format!("本机（{}）", side.pc_name), "最后保存"),
                            Some(_) => (side.pc_name.clone(), "发送于"),
                        };
                        let spoken = format!("使用 {name} 的存档");
                        resp.widget_info(move || {
                            WidgetInfo::labeled(WidgetType::Button, true, &spoken)
                        });
                        if in_reach(resp) {
                            choice = Some(match &side.id {
                                None => Choice::Here,
                                Some(id) => Choice::There(id.clone()),
                            });
                        }
                        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.label(theme::strong(name));
                            w::muted(
                                ui,
                                p,
                                format!(
                                    "{when} {} · {} · {} 个文件",
                                    timefmt::date_time(side.unix),
                                    timefmt::size(side.bytes),
                                    side.files
                                ),
                            );
                        });
                    });
                });
            }
            w::muted(
                ui,
                p,
                "未被选中的存档会保留为备份，可在“设置 → 存档备份”中查看。",
            );
            ui.add_space(8.0);
            later = in_reach(ui.button(if starting {
                "稍后再决定，先用本机存档开始"
            } else {
                "稍后再决定"
            }));
        });
    });
    if let Some(choice) = choice {
        app.sync_answer(choice);
    } else if later {
        app.sync_later();
    } else if modal.should_close() {
        // Esc: nothing is chosen and nothing starts.
        app.sync.dialog = None;
    }
}

/// PLAY, and the saves were only half replaced.
pub fn unfinished_saves(ctx: &egui::Context, app: &mut App, p: &Palette) {
    let Some(before) = app.unfinished.clone() else {
        return;
    };
    let (rest, back) = match &before {
        Before::Backup(path) => (
            format!(
                "之前的存档在备份 {} 中。当前内容也会先备份，然后再恢复。",
                path.file_name().unwrap_or_default().to_string_lossy()
            ),
            Some("恢复备份并开始游戏"),
        ),
        Before::Nothing => (
            "此前没有存档。请移开未完成的存档，然后重新导入你的存档。".to_owned(),
            Some("移开它们"),
        ),
        Before::Lost => (
            "未找到之前存档的备份。请在“设置 → 存档备份”中查找其他备份。".to_owned(),
            None,
        ),
    };
    let (mut restore, mut start, mut cancel) = (false, false, false);
    let modal = egui::Modal::new(egui::Id::new("unfinished-saves")).show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 64.0).min(480.0));
        in_window(ctx, ui, |ui| {
            ui.label(theme::heavy("你的存档只替换了一半").size(20.0));
            ui.label(format!(
                "上次启动器替换存档时未能完成（例如被关闭）。部分存档可能缺失或来自其他日期，游戏可能会重新开始。\n{rest}"
            ));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                cancel = in_reach(ui.button("取消"));
                start = in_reach(ui.button("用现有内容继续玩"));
                if let Some(back) = back {
                    restore = in_reach(w::primary(ui, p, back));
                }
            });
        });
    });
    if restore {
        app.go_back_to_saves();
    } else if start {
        app.play_with_these_saves();
    } else if cancel || modal.should_close() {
        // Nothing is chosen and nothing starts; the next PLAY asks again.
        app.unfinished = None;
    }
}

fn saves_arriving(ctx: &egui::Context, app: &mut App, p: &Palette, why: &str) {
    let (mut again, mut start, mut cancel) = (false, false, false);
    let modal = egui::Modal::new(egui::Id::new("saves-arriving")).show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 64.0).min(480.0));
        in_window(ctx, ui, |ui| {
            ui.label(theme::heavy("最新存档尚未全部到达").size(20.0));
            ui.label(format!(
                "尚未到达：{why}。\n请等待云盘程序完成同步后再查看。如果现在开始，将使用本机存档，之后会询问你要保留哪一份。"
            ));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                cancel = in_reach(ui.button("取消"));
                start = in_reach(ui.button("使用本机存档开始"));
                again = in_reach(w::primary(ui, p, "重新检查"));
            });
        });
    });
    if again {
        app.sync.dialog = None;
        app.play();
    } else if start {
        app.sync_later();
    } else if cancel || modal.should_close() {
        app.sync.dialog = None;
    }
}
