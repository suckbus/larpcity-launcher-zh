// SPDX-License-Identifier: GPL-3.0-or-later
//! The PC checks: their page, the line on Home, and the question before the game starts.

use super::overlays::{in_reach, in_window};
use crate::core::Os;
use crate::core::pccheck::{Check, Help, State, summary};
use crate::ui::app::{Action, App, Page};
use crate::ui::theme::{self, Palette};
use crate::ui::widgets as w;
use eframe::egui::{self, RichText, Ui};

/// The words on the button beside an advice.
fn button(help: Help) -> String {
    match help {
        Help::Windows(page) => format!("打开 {}", page.label()),
        Help::Driver(_) => "打开驱动下载页".to_owned(),
        Help::ShaderHeap => "查看设置方法".to_owned(),
        Help::Recommended => "查看推荐设置".to_owned(),
    }
}

pub fn page(ui: &mut Ui, app: &mut App, p: &Palette) {
    ui.heading("电脑检查");
    ui.add_space(4.0);
    w::muted(
        ui,
        p,
        "此电脑上哪些情况会导致游戏崩溃或卡顿，以及如何应对。启动器只做检查：不会更改任何内容，也不会发送任何数据。",
    );
    if app.os == Os::Linux {
        w::muted(ui, p, "在 Linux 上仅检查内存和显卡。");
    }
    ui.add_space(8.0);
    let found = app.pc_checks();
    let mut again = false;
    ui.horizontal_wrapped(|ui| {
        let says = match &found {
            Some(checks) => summary(checks),
            None => "正在检查此电脑…".to_owned(),
        };
        ui.label(theme::strong(says).size(16.0));
        ui.add_space(8.0);
        again = ui
            .add_enabled(!app.pc_pending(), egui::Button::new("重新检查"))
            .clicked();
    });
    if again {
        app.read_shader_heap();
        app.check_pc_again();
    }
    let found = found.unwrap_or_default();
    let mut help = None;
    for (state, title, glyph, colour) in [
        (State::Danger, "可能导致游戏终止", "⚠", p.danger),
        (State::Look, "值得留意", "ℹ", p.accent_text),
        (State::Unknown, "未知，且未见异常", "–", p.text_muted),
        (State::Fine, "正常", "✔", p.success),
    ] {
        let mut checks = found.iter().filter(|c| c.state == state).peekable();
        if checks.peek().is_none() {
            continue;
        }
        w::heading(ui, p, title);
        for check in checks {
            if check.advice.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(glyph).color(colour));
                    ui.label(theme::strong(check.name));
                    ui.label(RichText::new(&check.value).color(p.text_muted));
                });
            } else {
                w::card(ui, p, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(glyph).color(colour));
                        ui.label(theme::strong(check.name));
                        ui.label(&check.value);
                    });
                    ui.label(&check.advice);
                    if let Some(offer) = check.help
                        && ui.button(button(offer)).clicked()
                    {
                        help = Some(offer);
                    }
                });
            }
        }
    }
    if let Some(help) = help {
        app.help_with_pc(help);
    }
}

/// The line on Home, when there is something it does not say already.
pub fn note(ui: &mut Ui, app: &mut App, p: &Palette) {
    let found = app.pc_findings();
    if found.is_empty() {
        return;
    }
    let danger = found.iter().any(|c| c.state == State::Danger);
    ui.horizontal_wrapped(|ui| {
        let (text, colour) = if danger {
            ("警告：此电脑上存在可能导致游戏终止的问题。".to_owned(), p.text)
        } else {
            let mut names: Vec<&str> = Vec::new();
            for name in found.iter().map(|c| c.name) {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            (
                format!("提示：“电脑检查”有给你的建议：{}。", names.join(", ")),
                p.text_muted,
            )
        };
        ui.label(RichText::new(text).color(colour));
        if w::text_button(ui, "查看电脑检查").clicked() {
            app.run_action(Action::Go(Page::PcChecks));
        }
        if !danger && w::text_button(ui, "不再提示").clicked() {
            app.pc_findings_seen();
        }
    });
}

/// PLAY, and something found just now can end the game.
pub fn question(ctx: &egui::Context, app: &mut App, p: &Palette) {
    let Some(found) = app.pc.question.clone() else {
        return;
    };
    let (mut show, mut start, mut cancel) = (false, false, false);
    let modal = egui::Modal::new(egui::Id::new("pc-question")).show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 64.0).min(520.0));
        in_window(ctx, ui, |ui| {
            ui.label(theme::heavy("当前此电脑上的游戏可能无法正常运行").size(20.0));
            for Check { name, value, advice, .. } in &found {
                ui.label(theme::strong(format!("{name}：{value}")));
                ui.label(advice);
                ui.add_space(4.0);
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                cancel = in_reach(ui.button("取消"));
                start = in_reach(ui.button("仍然开始游戏"));
                show = in_reach(w::primary(ui, p, "查看电脑检查"));
            });
        });
    });
    if show {
        app.pc.question = None;
        app.run_action(Action::Go(Page::PcChecks));
    } else if start {
        app.play_on_this_pc();
    } else if cancel || modal.should_close() {
        // Nothing starts; the next PLAY looks again.
        app.pc.question = None;
    }
}
