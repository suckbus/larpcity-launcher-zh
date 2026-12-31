// SPDX-License-Identifier: GPL-3.0-or-later
//! The first-start steps: game folder, save and cache folders, the PC and the settings
//! for it, look, and for a player without settings also how the game opens.

use super::{drag_area, folder_rows, game_icon, game_title, window_buttons};
use crate::core::config::Theme;
use crate::ui::app::first_window::SetupStep;
use crate::ui::app::{App, Pick};
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::{self as w, Art};
use eframe::egui::{self, Align, Key, Layout, RichText, Ui, Vec2};

pub fn show(ctx: &egui::Context, app: &mut App, art: &mut Art, p: &Palette) {
    egui::CentralPanel::default()
        .frame(egui::Frame::new())
        .show(ctx, |ui| {
            let full = ui.max_rect();
            w::glows(ui, full, p, app.cfg.theme == Theme::Dark);
            drag_area(ui, app, "onboarding-drag");
            ui.add_space(8.0);
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), 32.0),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.add_space(8.0);
                    ui.spacing_mut().item_spacing.x = 0.0;
                    window_buttons(ui, app, p);
                },
            );
            let steps = app.setup_steps();
            let at = app.onboarding_step.min(steps.len() - 1);
            let step = steps[at];
            if step != SetupStep::Pc {
                app.left_pc_step();
            }
            // The step and the buttons under it, as high as they were drawn last.
            let measured = egui::Id::new(("setup-heights", at));
            let (content, buttons) = ui.data(|d| d.get_temp(measured)).unwrap_or((0.0, 0.0));
            let room = ui.available_height();
            let tight = content + buttons + LEAST_AIR > room;
            let spared = if tight { SPARED } else { 0.0 };
            // In the middle where there is room, and the empty part above gives way first.
            let air = (room - content - buttons).min(full.height() * 0.14).max(LEAST_AIR);
            ui.add_space(air);
            let page = ui
                .scope(|ui| {
                    // Seen without the pointer on it: it is the sign that there is more.
                    let bar = &mut ui.spacing_mut().scroll;
                    bar.floating_width = 6.0;
                    bar.dormant_handle_opacity = 0.7;
                    bar.dormant_background_opacity = 0.4;
                    // Nothing of the step is drawn past the line above the buttons.
                    ui.visuals_mut().clip_rect_margin = 0.0;
                    w::scroll()
                        .id_salt(("setup", at))
                        .auto_shrink([false, true])
                        .min_scrolled_height(0.0)
                        .max_height(room - air - (buttons - spared))
                        .show(ui, |ui| {
                            w::page_keys(ui);
                            ui.vertical_centered(|ui| match step {
                                SetupStep::Folder => step_folder(ui, app, art, p),
                                SetupStep::Game => step_game(ui, app, art, p),
                                SetupStep::Pc => step_pc(ui, app, p),
                                SetupStep::Window => step_window(ui, app, p),
                                SetupStep::Look => step_look(ui, app, art, p),
                            });
                        })
                })
                .inner;
            w::scroll_bar(ui, p, &page, "页面滚动条");
            let top = page.inner_rect.bottom();
            if tight {
                ui.painter().hline(full.x_range(), top, egui::Stroke::new(1.0_f32, p.border));
            }
            ui.vertical_centered(|ui| under_step(ui, app, p, step, at, tight));
            let now = (page.content_size.y, ui.cursor().top() - top + spared);
            if (now.0 - content).abs() > 0.5 || (now.1 - buttons).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(measured, now));
                ui.ctx().request_discard("the setup's heights changed");
            }
        });
}

/// The least space between the window's own buttons and the step.
const LEAST_AIR: f32 = 8.0;
/// What the gaps under the buttons give up when the step does not fit.
const SPARED: f32 = 32.0;

/// The buttons of a step, which stay in view while the step above them scrolls, and
/// where in the setup it is.
fn under_step(ui: &mut Ui, app: &mut App, p: &Palette, step: SetupStep, at: usize, tight: bool) {
    // Together these give up SPARED.
    let [pager, end] = if tight { [8.0, 8.0] } else { [32.0, 16.0] };
    let settings = step == SetupStep::Pc && app.setup_pc.any_ticked();
    let next = match step {
        // It goes on by choosing a folder.
        SetupStep::Folder => None,
        SetupStep::Pc if settings => Some("使用这些设置"),
        SetupStep::Game | SetupStep::Pc | SetupStep::Window => Some("继续"),
        SetupStep::Look => Some("开始使用"),
    };
    if let Some(next) = next {
        ui.add_space(16.0);
        centred_row(ui, 282.0, 46.0, |ui| {
            if w::secondary_pill(ui, "返回").clicked() {
                app.onboarding_step = at - 1;
            }
            if w::primary_pill(ui, p, next, 190.0).clicked() {
                match step {
                    SetupStep::Look => return app.finish_onboarding(),
                    SetupStep::Pc => app.setup_pc.agreed = settings,
                    SetupStep::Window => app.first_window.skipped = false,
                    SetupStep::Folder | SetupStep::Game => {}
                }
                app.onboarding_step = at + 1;
            }
        });
    }
    if step != SetupStep::Look {
        ui.add_space(4.0);
        // Goes on without changing anything of the player's.
        if w::text_button(ui, "跳过此步骤").clicked() {
            match step {
                SetupStep::Pc => app.setup_pc.agreed = false,
                SetupStep::Window => app.first_window.skipped = true,
                SetupStep::Folder | SetupStep::Game | SetupStep::Look => {}
            }
            app.onboarding_step = at + 1;
        }
    }
    ui.add_space(pager);
    // The pager says where you are in words as well as dots.
    let of = app.setup_steps().len();
    let at = app.onboarding_step.min(of - 1);
    w::pager(ui, p, at, of);
    w::muted(ui, p, format!("第 {} 步，共 {of} 步", at + 1));
    if app.cfg.onboarded && w::text_button(ui, "关闭引导").clicked() {
        app.close_setup();
    }
    ui.add_space(end);
}

fn title(ui: &mut Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(theme::heavy(text).size(34.0));
    ui.add_space(4.0);
}

/// A centred row of the given width, or a centred column when the window is too narrow for it.
fn centred_row(ui: &mut Ui, width: f32, height: f32, add: impl FnOnce(&mut Ui)) {
    if ui.available_width() >= width {
        ui.allocate_ui_with_layout(
            Vec2::new(width, height),
            Layout::left_to_right(Align::Center),
            add,
        );
    } else {
        ui.vertical_centered(add);
    }
}

fn step_folder(ui: &mut Ui, app: &mut App, art: &Art, p: &Palette) {
    ui.add(
        egui::Image::new(&art.mark)
            .tint(p.text)
            .fit_to_exact_size(Vec2::splat(72.0))
            .alt_text("LarpCity"),
    );
    title(ui, "选择游戏文件夹");
    ui.label(
        RichText::new("选择包含 appxmanifest.xml 和游戏可执行文件的文件夹。")
            .color(p.text_muted),
    );
    ui.add_space(16.0);
    centred_row(ui, 350.0, 46.0, |ui| {
        if w::primary_pill(ui, p, "选择文件夹", 190.0).clicked() {
            app.pick_folder(Pick::Game);
        }
        if w::secondary_pill(ui, "帮我查找")
            .on_hover_text(crate::core::game::search_hint(app.os))
            .clicked()
        {
            app.find_game();
        }
    });
    ui.add_space(16.0);
    let found = app.manifest_found();
    let mut go = false;
    centred_row(ui, 740.0, 36.0, |ui| {
        let width = (ui.available_width() - 320.0).clamp(220.0, 420.0);
        let edit = w::labelled_edit(
            ui,
            p,
            "或输入文件夹路径：",
            &mut app.path_input,
            crate::core::game::example_dir(app.os),
            width,
        );
        go = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        // The filled button is the one that will work.
        go |= if found == Some(true) {
            w::primary(ui, p, "使用此文件夹").clicked()
        } else {
            let resp = ui.button("使用此文件夹");
            w::scroll_into_view_on_focus(&resp);
            resp.clicked()
        };
    });
    // Said in words under the field while typing, before anything is pressed.
    match found {
        Some(true) => {
            status(ui, p, "✔", p.success, "已找到 appxmanifest.xml");
        }
        Some(false) => {
            w::muted(ui, p, "此处未找到 appxmanifest.xml");
        }
        None => {}
    }
    if go && !app.path_input.trim().is_empty() {
        let dir = app.path_input.clone();
        if app.choose_game_dir(&dir) {
            app.onboarding_step = 1;
        }
    }
    if app.found_games.len() > 1 {
        ui.add_space(8.0);
        w::muted(ui, p, "找到多个游戏，请选择一个：");
        let mut chosen = None;
        for g in &app.found_games {
            let text = format!("{}  ·  {}", g.title, g.dir.display());
            let resp = ui.button(text);
            w::scroll_into_view_on_focus(&resp);
            if resp.clicked() {
                chosen = Some(g.dir.to_string_lossy().into_owned());
            }
        }
        if let Some(dir) = chosen {
            app.path_input = dir.clone();
            if app.choose_game_dir(&dir) {
                app.found_games.clear();
                app.onboarding_step = 1;
            }
        }
    }
    if let Some(e) = &app.onboarding_error {
        ui.add_space(8.0);
        status(ui, p, "⚠", p.danger, &format!("问题：{e}"));
    }
}

fn step_game(ui: &mut Ui, app: &mut App, art: &mut Art, p: &Palette) {
    game_icon(ui, app, art, p, 88.0);
    title(ui, &game_title(app));
    ui.add_space(8.0);
    let width = ui.available_width().min(460.0);
    ui.allocate_ui(Vec2::new(width, 0.0), |ui| folder_rows(ui, app, p));
}

/// How many of the findings have room here; the page has all of them.
const FINDINGS: usize = 3;

fn step_pc(ui: &mut Ui, app: &mut App, p: &Palette) {
    app.look_for_setup();
    title(ui, "检查你的电脑");
    ui.label(
        RichText::new("哪些情况会让游戏在此电脑上崩溃或卡顿，以及适合你这类显卡的最佳设置。")
            .color(p.text_muted),
    );
    ui.add_space(16.0);
    let width = ui.available_width().min(640.0);
    ui.allocate_ui_with_layout(Vec2::new(width, 0.0), Layout::top_down(Align::Min), |ui| {
        w::card(ui, p, |ui| {
            ui.set_width(ui.available_width());
            let memory = match (app.sys.ram_mb + 512) >> 10 {
                0 => String::new(),
                gb => format!("，内存 {gb} GB"),
            };
            ui.label(theme::strong(format!("{}{memory}", app.gpu.summary())));
            match app.pc_checks() {
                None => w::muted(ui, p, "正在检查此电脑…"),
                Some(checks) => ui.label(crate::core::pccheck::summary(&checks)),
            };
            let found = app.setup_findings();
            for check in found.iter().take(FINDINGS) {
                ui.add_space(4.0);
                ui.label(theme::strong(format!("{}：{}", check.name, check.value)));
                w::muted(ui, p, &check.advice);
            }
            if !found.is_empty() {
                ui.add_space(4.0);
                w::muted(ui, p, match found.len().saturating_sub(FINDINGS) {
                    0 => "之后可在窗口底部边缘的“电脑检查”中再次查看。".to_owned(),
                    more => format!("另有 {more} 项，全部内容可在窗口底部边缘的“电脑检查”中再次查看。"),
                });
            }
        });
        ui.add_space(8.0);
        w::card(ui, p, |ui| {
            ui.set_width(ui.available_width());
            ui.label(theme::strong("推荐设置"));
            match &mut app.setup_pc.review {
                None => {
                    ui.label(&app.setup_pc.none);
                }
                Some(review) => {
                    super::recommend::items(ui, p, review);
                    w::muted(ui, p, "引导结束后只会应用已勾选的项。可在“设置”中使用“还原我的设置”撤销。");
                }
            }
        });
    });
}

fn step_window(ui: &mut Ui, app: &mut App, p: &Palette) {
    title(ui, "游戏以何种方式打开？");
    ui.label(RichText::new("点击“继续”将采用带勾选的选项。").color(p.text_muted));
    ui.add_space(16.0);
    centred_row(ui, 484.0, 200.0, |ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        for (full, name, what) in [
            (true, "全屏", "游戏铺满整个屏幕。"),
            (false, "窗口", "游戏在窗口中打开，周围仍可看到桌面。"),
        ] {
            ui.allocate_ui_with_layout(
                Vec2::new(230.0, 200.0),
                Layout::top_down(Align::Center),
                |ui| {
                    let selected = app.first_window.full_screen == full;
                    if w::window_card(ui, p, full, selected, name).clicked() {
                        app.first_window.full_screen = full;
                    }
                    ui.label(theme::strong(name));
                    ui.label(RichText::new(what).color(p.text_muted));
                },
            );
        }
    });
    ui.label("随时可以更改：在“设置 → 窗口模式”中，或游玩时按 Alt+Enter。");
}

fn step_look(ui: &mut Ui, app: &mut App, art: &Art, p: &Palette) {
    let dark = app.cfg.theme == Theme::Dark;
    ui.label(RichText::new(if dark { "🌙" } else { "☀" }).size(64.0));
    title(ui, "选择外观");
    ui.add_space(8.0);
    // The two cards are one centred pair, each with its name under it.
    centred_row(ui, 424.0, 156.0, |ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        for (look, name) in [(Theme::Light, "浅色"), (Theme::Dark, "深色")] {
            ui.allocate_ui_with_layout(
                Vec2::new(200.0, 156.0),
                Layout::top_down(Align::Center),
                |ui| {
                    let selected = app.cfg.theme == look;
                    if w::look_card(ui, p, art, look == Theme::Dark, selected, name).clicked() {
                        app.cfg.theme = look;
                    }
                    ui.label(theme::strong(name));
                },
            );
        }
    });
}

/// A line of status on the glowing background: the words in the text colour, which
/// keeps its contrast over the glows, and only the mark in colour.
fn status(ui: &mut Ui, p: &Palette, mark: &str, colour: egui::Color32, text: &str) {
    let mut job = egui::text::LayoutJob::default();
    let font = egui::FontId::proportional(14.5);
    job.append(mark, 0.0, egui::TextFormat::simple(font.clone(), colour));
    job.append(text, 6.0, egui::TextFormat::simple(font, p.text));
    job.wrap.max_width = ui.available_width().min(560.0);
    job.halign = Align::Center;
    ui.label(job);
}