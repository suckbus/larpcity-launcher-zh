// SPDX-License-Identifier: GPL-3.0-or-later
//! The recommended settings: their row on the Settings page, and the review that
//! shows every change before it is made.

use crate::core::recommend::{Review, label, shown, text};
use crate::ui::app::App;
use crate::ui::theme::{self, Palette};
use crate::ui::widgets as w;
use eframe::egui::{self, Ui};

/// The first row of the Settings page.
pub fn row(ui: &mut Ui, app: &mut App, p: &Palette) {
    w::field(
        ui,
        p,
        "推荐设置",
        "",
        "与你显卡相近的玩家反馈效果最好的设置。你会先看到每项改动，且可以撤销。",
        "",
        |ui, _| {
            ui.horizontal_wrapped(|ui| {
                if w::primary(ui, p, "使用推荐设置").clicked() {
                    app.review_recommended();
                }
                if app.undo_offered()
                    && ui.button("还原我的设置").clicked()
                {
                    app.undo_recommended();
                }
            });
            w::muted(ui, p, format!("你的显卡：{}", app.gpu.summary()));
        },
    );
}

/// Every change, with a tick for each.
pub fn items(ui: &mut Ui, p: &Palette, review: &mut Review) {
    for item in &mut review.items {
        let key = item.change.line.key;
        let name = label(key);
        let now = shown(key, &item.change.from);
        if let Some(why) = &item.left {
            ui.label(theme::strong(format!("{name}：未更改")));
            w::muted(ui, p, why.as_str());
        } else {
            let to = shown(key, item.change.line.value);
            ui.checkbox(&mut item.on, theme::strong(format!("{name}：{to}")));
            w::muted(ui, p, format!("当前：{now}。{}", text(item.change.line.why)));
            if key == "console" {
                w::muted(ui, p, "启动器每次启动时都会选择主机配置，F10 无法更改。");
            }
            if let Some(note) = item.note {
                w::muted(ui, p, note);
            }
        }
        ui.add_space(8.0);
    }
}

pub fn review(ctx: &egui::Context, app: &mut App, p: &Palette) {
    let Some(mut review) = app.recommended.clone() else {
        return;
    };
    let window = ctx.content_rect();
    let mut choice = None;
    let modal = egui::Modal::new(egui::Id::new("recommended")).show(ctx, |ui| {
        ui.set_width((window.width() - 64.0).min(560.0));
        ui.label(theme::heavy(text("recommend.title")).size(20.0));
        w::muted(ui, p, review.card.as_str());
        if let Some(why) = review.again {
            ui.label(theme::strong(format!(
                "{why} 未设置任何内容。以下是当前列表。"
            )));
        }
        ui.add_space(8.0);
        // The buttons stay in the window however long the list is.
        let list = w::scroll()
            .max_height((window.height() - 240.0).max(120.0))
            .show(ui, |ui| {
                w::page_keys(ui);
                items(ui, p, &mut review);
            });
        w::scroll_bar(ui, p, &list, "推荐设置滚动条");
        ui.add_space(8.0);
        let any = review.items.iter().any(|i| i.on && i.left.is_none());
        ui.horizontal(|ui| {
            if ui.button("取消").clicked() {
                choice = Some(false);
            }
            ui.add_enabled_ui(any, |ui| {
                if w::primary(ui, p, "应用这些设置").clicked() {
                    choice = Some(true);
                }
            });
        });
    });
    if choice == Some(true) {
        app.recommended = None;
        app.apply_recommended(&review);
    } else if choice == Some(false) || modal.should_close() {
        app.recommended = None;
    } else {
        app.recommended = Some(review);
    }
}