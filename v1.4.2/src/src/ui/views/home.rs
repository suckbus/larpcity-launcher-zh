// SPDX-License-Identifier: GPL-3.0-or-later
//! Home: the banner, the current game, PLAY, statistics and the achievements strip.

use super::{WIDE, game_icon, game_title, padded};
use crate::core::benchmark::{self, Outcome};
use crate::core::config::{ConsoleProfile, Theme};
use crate::core::{achievements, timefmt};
use crate::ui::app::sync::Dialog;
use crate::ui::app::{Action, App, FOLDERS_SECTION, Page, Pick};
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::{self as w, Art};
use eframe::egui::{self, Align, Layout, RichText, Sense, Ui, Vec2};
use std::time::{Duration, Instant};

pub fn home(ui: &mut Ui, app: &mut App, art: &mut Art, p: &Palette) {
    banner(ui, app, art, p);
    let below = ui.cursor().top();
    padded(ui, |ui| {
        let wide = ui.available_width() >= WIDE;
        title_row(ui, app, art, p, wide);
        ui.add_space(8.0);
        super::own_folder::offer(ui, app);
        play_row(ui, app, p, wide);
        if let Some(gb) = app.small_card_offer() {
            small_card_offer(ui, app, p, gb);
        } else if let Some(why) = app.console_held() {
            console_held(ui, app, p, &why);
        } else if let Some(advice) = app.gpu.console_advice(app.console_profile()) {
            ui.label(RichText::new(advice).color(p.text_muted));
        }
        if app.shader_heap_too_small() {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("提示：NVIDIA 着色器堆对 LARP 来说过小，游戏可能因此崩溃。")
                        .color(p.text_muted),
                );
                if w::text_button(ui, "查看设置方法").clicked() {
                    app.go_to_section(FOLDERS_SECTION);
                }
            });
        }
        if app.sys.preflight.power_saver_active == Some(true) {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(
                        "警告：Windows 节能模式已开启。它会限制 CPU 加速频率，并可能加重帧时间卡顿。请切换到“平衡”或“高性能”。",
                    )
                    .color(p.text),
                );
                if w::text_button(ui, "打开 Windows 电源设置").clicked() {
                    app.open_power_settings();
                }
            });
        }

        super::pc_checks::note(ui, app, p);
        super::old_switches::note(ui, app, p);
        if app.game.is_none() {
            ui.label(
                RichText::new(
                    "提示：尚未设置游戏文件夹。请在“设置 → 游戏与文件夹”中选择。",
                )
                .color(p.text_muted),
            );
        }
        super::carry::offer(ui, app);
        if let Some(tag) = app.newer_version().map(|r| r.tag.clone()) {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!("提示：LARP {tag} 已发布。")).color(p.text_muted),
                );
                if w::text_button(ui, "查看新版本")
                    .on_hover_text("打开“版本”页面。在你于其中选择前不会安装任何内容。")
                    .clicked()
                {
                    app.run_action(Action::Go(Page::Versions));
                }
            });
        }
        // The message about it leaves while the game covers this window; this stays.
        if let Some(mode) = app.safe_mode {
            ui.label(RichText::new(format!("提示：{}", mode.message())).color(p.text_muted));
        }
        if app.sync.question.is_some() {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("提示：存档同步需要你在两个版本之间做出选择。")
                        .color(p.text_muted),
                );
                if w::text_button(ui, "选择存档").clicked() {
                    app.sync.dialog = Some(Dialog::Choose { starting: false });
                }
            });
        }
        benchmark_panel(ui, app, p);
        statistics(ui, app, p);
        achievement_strip(ui, app, p);
    });
    // What the rest of the page needed, for the banner's height in the next frame.
    let needed = ui.cursor().top() - below;
    let id = egui::Id::new(BELOW_BANNER);
    let before: Option<f32> = ui.ctx().data(|d| d.get_temp(id));
    if before.is_none_or(|b| (b - needed).abs() > 0.5) {
        ui.ctx().data_mut(|d| d.insert_temp(id, needed));
        ui.ctx().request_repaint();
    }
}

/// Where the height of everything under the banner is remembered between frames.
const BELOW_BANNER: &str = "home-below-banner";
const PLAYTIME_CACHE: &str = "home-playtime-seconds";
const PLAYTIME_CACHE_TTL: Duration = Duration::from_secs(1);

/// Home is immediate-mode: do not walk every profile directory on every frame.
fn cached_playtime(ctx: &egui::Context, now: Instant, read: impl FnOnce() -> u64) -> u64 {
    let id = egui::Id::new(PLAYTIME_CACHE);
    if let Some((at, seconds)) = ctx.data(|d| d.get_temp::<(Instant, u64)>(id)) {
        let age = now.saturating_duration_since(at);
        if age < PLAYTIME_CACHE_TTL {
            // Only here: a read that asked for the next one would never let Home rest.
            ctx.request_repaint_after(PLAYTIME_CACHE_TTL - age);
            return seconds;
        }
    }

    let seconds = read();
    ctx.data_mut(|d| d.insert_temp(id, (now, seconds)));
    seconds
}

/// The game's own picture, read from the player's folder (or one the player chose).
/// Without one the banner stays low: a glow and the palm mark.
fn banner(ui: &mut Ui, app: &mut App, art: &mut Art, p: &Palette) {
    let width = ui.available_width();
    let picture = app
        .banner()
        .and_then(|path| art.game_image(ui.ctx(), &path));
    // The banner takes what the rest of the page leaves, so the achievements row is
    // not cut off by the footer; in a small window it keeps a strip and the page scrolls.
    let below: f32 = ui
        .ctx()
        .data(|d| d.get_temp(egui::Id::new(BELOW_BANNER)))
        .unwrap_or(440.0);
    let room = ui.clip_rect().height() - below - 8.0;
    let height = if picture.is_some() {
        (width * 0.26).min(320.0).min(room).max(96.0)
    } else {
        (width * 0.2).min(160.0).min(room).max(72.0)
    };
    // Pointer only (a right-click menu); the same choices are in Settings for the keyboard.
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::CLICK);
    match &picture {
        Some(tex) => w::banner(ui, rect, tex, p.bg),
        None => w::empty_banner(ui, rect, p, art, app.cfg.theme == Theme::Dark),
    }
    resp.context_menu(|ui| {
        if ui.button("更换横幅图片…").clicked() {
            app.pick_folder(Pick::Banner);
            ui.close();
        }
        if !app.cfg.banner.is_empty() && ui.button("使用游戏自带的图片").clicked() {
            app.cfg.banner.clear();
            app.save_cfg();
            ui.close();
        }
    });
}

fn setup_guide(ui: &mut Ui, app: &mut App) {
    let resp = ui
        .button("打开安装指南 ↗")
        .on_hover_text(crate::SETUP_GUIDE_URL);
    w::scroll_into_view_on_focus(&resp);
    if resp.clicked() {
        app.open_url(crate::SETUP_GUIDE_URL);
    }
}

fn version_chip(ui: &mut Ui, app: &mut App) {
    let chip = match (
        app.game
            .as_ref()
            .map(|g| g.version.clone())
            .filter(|v| !v.is_empty()),
        app.larp_version(),
    ) {
        (Some(game), Some(larp)) => format!("游戏版本 {game} · LARP {larp}"),
        (Some(game), None) => format!("游戏版本 {game} · LARP 未安装"),
        (None, Some(larp)) => format!("LARP {larp}"),
        (None, None) => "LARP 未安装".to_owned(),
    };
    let resp = ui.button(chip).on_hover_text("打开“版本”页面");
    w::scroll_into_view_on_focus(&resp);
    if resp.clicked() {
        app.run_action(Action::Go(Page::Versions));
    }
}

fn title_row(ui: &mut Ui, app: &mut App, art: &mut Art, p: &Palette, wide: bool) {
    ui.horizontal(|ui| {
        game_icon(ui, app, art, p, 56.0);
        ui.add_space(4.0);
        // Plain words beside the icon: a frame here read like a field to type in.
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(
                theme::strong("当前游戏")
                    .size(11.0)
                    .color(p.text_muted)
                    .extra_letter_spacing(0.8),
            );
            ui.label(theme::heavy(game_title(app)).size(26.0));
        });
        ui.add_space(8.0);
        if wide {
            version_chip(ui, app);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                setup_guide(ui, app)
            });
        }
    });
    if !wide {
        ui.horizontal_wrapped(|ui| {
            version_chip(ui, app);
            setup_guide(ui, app);
        });
    }
}

/// The small graphics card profile, for a card it is made for: nothing changes before the
/// player says so, and one click puts the offer away for good.
fn small_card_offer(ui: &mut Ui, app: &mut App, p: &Palette, gb: u64) {
    ui.add_space(8.0);
    w::card(ui, p, |ui| {
        ui.set_width(ui.available_width());
        ui.label(theme::strong(format!(
            "此显卡有 {gb} GB 显存"
        )));
        ui.label(
            RichText::new(
                "小型显卡配置可让游戏适配此显存：1280x720、更低纹理、更短视距和更少车辆。游戏将以 Series S 模式运行；Series X 与 Series S 不会共享全部数据。你自己的设置会保留，关闭该配置后恢复。",
            )
            .color(p.text_muted),
        );
        ui.horizontal(|ui| {
            if w::primary(ui, p, "使用该配置").clicked() {
                app.use_small_card();
            }
            if w::text_button(ui, "不用了")
                .on_hover_text("该配置始终可在“设置 → 性能”中调整")
                .clicked()
            {
                app.decline_small_card();
            }
        });
    });
}

/// Series X is chosen and the game starts as Series S: why, and the way back. The choice
/// itself stays as it is until the player presses the button.
fn console_held(ui: &mut Ui, app: &mut App, p: &Palette, why: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(why).color(p.text));
        if let Some(elsewhere) = app.small_card_overruled() {
            ui.label(RichText::new(elsewhere).color(p.text_muted));
        } else if w::text_button(ui, "关闭该配置").clicked() {
            app.switch_small_card_off();
        }
    });
}

/// The console the game is told it runs on. Its label is tied to it by the caller.
fn console_choice(ui: &mut Ui, app: &mut App) -> egui::Response {
    if app.small_card_on() {
        return ui
            .add_enabled_ui(false, |ui| {
                egui::ComboBox::from_id_salt("profile")
                    .width(128.0)
                    .selected_text(app.console_profile().label())
                    .show_ui(ui, |_| {})
                    .response
            })
            .inner
            .on_disabled_hover_text(
                "由小型显卡配置设定。请在“设置 → 性能”中关闭该配置，才能在此处选择。",
            );
    }
    let resp = egui::ComboBox::from_id_salt("profile")
        .width(128.0)
        .selected_text(app.cfg.profile.label())
        .show_ui(ui, |ui| {
            for profile in [ConsoleProfile::SeriesX, ConsoleProfile::SeriesS] {
                if ui
                    .selectable_value(&mut app.cfg.profile, profile, profile.label())
                    .changed()
                {
                    app.save_cfg();
                }
            }
        })
        .response
        .on_hover_text("启动游戏时使用的主机配置");
    w::scroll_into_view_on_focus(&resp);
    resp
}

fn mods_shortcut(ui: &mut Ui, app: &mut App) {
    if w::icon_button(ui, "🔌", "模组").clicked() {
        app.run_action(Action::Go(Page::Mods));
    }
}

fn settings_shortcut(ui: &mut Ui, app: &mut App) {
    if w::icon_button(ui, "⚙", "设置").clicked() {
        app.run_action(Action::Go(Page::Settings));
    }
}

fn play_controls_and_stats(ui: &mut Ui, app: &mut App, p: &Palette, wide: bool) {
    if app.running.is_some() {
        if w::primary_pill(ui, p, "■  停止", 140.0).clicked() {
            app.stop();
        }
    } else if app.copies.starting() {
        ui.add_enabled_ui(false, |ui| w::primary_pill(ui, p, "正在复制存档…", 140.0));
    } else if app.sync.starting() {
        ui.add_enabled_ui(false, |ui| {
            w::primary_pill(ui, p, "正在检查存档…", 140.0)
        });
        if w::text_button(ui, "不等待，直接开始")
            .on_hover_text("使用本机存档启动")
            .clicked()
        {
            app.start_without_sync();
        }
    } else if app.larp_installed() {
        let ready = app.can_play();
        let resp = ui
            .add_enabled_ui(ready.is_ok(), |ui| w::primary_pill(ui, p, "▶  开始游戏", 140.0))
            .inner;
        if let Err(why) = &ready {
            resp.clone().on_disabled_hover_text(why);
        }
        if resp.clicked() {
            app.play();
        }
        if wide {
            ui.add_space(6.0);
            benchmark_button(ui, app, &ready);
        }
    } else if w::primary_pill(ui, p, "⬇  安装 LARP", 190.0).clicked() {
        app.run_action(Action::Go(Page::Versions));
    }
    ui.add_space(16.0);
    let now = timefmt::now_unix();
    let playtime = cached_playtime(ui.ctx(), Instant::now(), || {
        crate::core::stats::playtime_seconds(&app.data_dir(), &app.stats)
    });
    let (unlocked, total) = achievements::summary(&app.achievements);
    w::stat(ui, p, "游玩时长", &timefmt::duration(playtime));
    ui.add_space(16.0);
    w::stat(
        ui,
        p,
        "上次游玩",
        &if app.running.is_some() {
            "现在".to_owned()
        } else {
            timefmt::relative_day(app.stats.last_played(), now)
        },
    );
    ui.add_space(16.0);
    w::stat(
        ui,
        p,
        "成就",
        &if total == 0 {
            "—".to_owned()
        } else {
            format!("{unlocked} / {total}")
        },
    );
    if wide {
        // Right-to-left: what is added first sits furthest right.
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            settings_shortcut(ui, app);
            mods_shortcut(ui, app);
            ui.add_space(8.0);
            let choice = console_choice(ui, app);
            let label = ui.label("主机配置");
            choice.labelled_by(label.id);
        });
    }
}

fn play_row(ui: &mut Ui, app: &mut App, p: &Palette, wide: bool) {
    if wide {
        ui.horizontal(|ui| play_controls_and_stats(ui, app, p, true));
    } else {
        // Wrap stats beneath the launch pill on narrow viewports so nothing clips sideways.
        ui.horizontal_wrapped(|ui| play_controls_and_stats(ui, app, p, false));
        ui.horizontal_wrapped(|ui| {
            if app.running.is_none()
                && !app.copies.starting()
                && !app.sync.starting()
                && app.larp_installed()
            {
                let ready = app.can_play();
                benchmark_button(ui, app, &ready);
            }
            let label = ui.label("主机配置");
            console_choice(ui, app).labelled_by(label.id);
            mods_shortcut(ui, app);
            settings_shortcut(ui, app);
        });
    }
}

fn benchmark_button(ui: &mut Ui, app: &mut App, ready: &Result<(), String>) {
    let tip = "在存档副本上运行 downtown 基准测试路线（构建 1.0.2.1；第 1 圈热身，第 2–3 圈计分）。不会自动更改设置或存档（游戏内 F10 的按键绑定修改仍会写入 controls.ini）。";
    let resp = ui
        .add_enabled_ui(ready.is_ok(), |ui| w::secondary_pill(ui, "基准测试"))
        .inner;
    let resp = match ready {
        Ok(()) => resp.on_hover_text(tip),
        Err(why) => resp.on_disabled_hover_text(why),
    };
    if resp.clicked() {
        app.benchmark();
    }
}

fn completed_result_card(
    ui: &mut Ui,
    app: &mut App,
    p: &Palette,
    res: &benchmark::BenchResult,
    still_running: bool,
) {
    let status = if still_running {
        "状态：已完成（结果已锁定；游戏仍在运行，按“停止”关闭）· 仅统计游戏实际呈现帧（不含生成帧）"
    } else {
        "状态：已完成 · 仅统计游戏实际呈现帧（不含生成帧）"
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(theme::strong("基准测试完成：downtown"));
        w::muted(ui, p, status);
    });
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        w::stat(ui, p, "平均帧率", &format!("{:.2}", res.fps));
        ui.add_space(12.0);
        w::stat(ui, p, "1% Low 帧率", &format!("{:.2}", res.low1_fps));
        ui.add_space(12.0);
        w::stat(ui, p, "p99 毫秒", &format!("{:.2}", res.p99_ms));
        ui.add_space(12.0);
        w::stat(ui, p, "中位数（毫秒）", &format!("{:.2}", res.median_ms));
        ui.add_space(12.0);
        w::stat(ui, p, "p95 毫秒", &format!("{:.2}", res.p95_ms));
        ui.add_space(12.0);
        w::stat(ui, p, "最长帧（毫秒）", &format!("{:.1}", res.longest_ms));
        ui.add_space(12.0);
        w::stat(ui, p, ">50 毫秒", &res.over_50ms.to_string());
    });
    ui.add_space(4.0);
    let save = if res.save_id.is_empty() {
        "unknown"
    } else {
        &res.save_id
    };
    let build = if res.build.is_empty() {
        "unknown"
    } else {
        &res.build
    };
    let mut meta = format!(
        "存档 {save} · {} 帧 · {:.1} 秒 · {} · {build} · 日志 {}",
        res.frames, res.seconds, res.profile, res.log_name
    );
    if let Some(gap) = res.route_update_gap_s {
        meta.push_str(&format!(" · 路线更新间隔 {gap:.1} 秒"));
    }
    w::muted(ui, p, meta);
    w::muted(ui, p, benchmark::low_note(res));
    w::muted(ui, p, res.fg_shown.note());
    ui.horizontal_wrapped(|ui| {
        if w::text_button(ui, "复制结果")
            .on_hover_text("复制纯文本基准测试摘要")
            .clicked()
        {
            ui.ctx().copy_text(benchmark::result_card(res));
        }
        if !still_running && w::text_button(ui, "关闭").clicked() {
            app.benchmark.dismiss();
        }
    });
}

fn benchmark_panel(ui: &mut Ui, app: &mut App, p: &Palette) {
    if app.benchmark.active {
        if let Some(res) = app.benchmark.completed_result().cloned() {
            ui.add_space(10.0);
            w::card(ui, p, |ui| {
                ui.set_width(ui.available_width());
                completed_result_card(ui, app, p, &res, true);
            });
            return;
        }
        if let Some(phase) = app.benchmark.phase() {
            ui.add_space(10.0);
            w::card(ui, p, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(theme::strong("正在运行基准测试：downtown"));
                    w::muted(ui, p, format!("状态：{}", phase.label()));
                });
                if let Some(detail) = app.benchmark.detail() {
                    ui.label(RichText::new(detail).color(p.text));
                }
                let mut meta = vec![
                    "仅统计游戏实际呈现帧（不含生成帧）。".to_owned(),
                    "不会自动更改设置或存档（F10 的按键绑定修改仍会写入 controls.ini）。".to_owned(),
                ];
                if let Some(save) = app.benchmark.save_id() {
                    meta.push(format!("存档 {save}"));
                }
                if let Some(log_name) = app.benchmark.log_name() {
                    meta.push(format!("日志 {log_name}"));
                }
                w::muted(ui, p, meta.join(" · "));
                if !phase.is_terminal() && app.benchmark.frame_gen_seen() {
                    w::muted(
                        ui,
                        p,
                        "提示：帧生成已启用；生成帧不计入。",
                    );
                }
                if app.benchmark.user_ps1_note {
                    w::muted(
                        ui,
                        p,
                        "提示：基准测试启动时不执行 user.ps1。",
                    );
                }
            });
        }
        return;
    }
    let Some(last) = app.benchmark.last.clone() else {
        return;
    };
    ui.add_space(10.0);
    w::card(ui, p, |ui| {
        ui.set_width(ui.available_width());
        match &last {
            Outcome::Completed(res) => completed_result_card(ui, app, p, res, false),
            Outcome::NoResult {
                reason,
                save_id,
                profile,
                log_name,
                frame_gen_seen,
                ..
            } => {
                ui.label(theme::strong("基准测试：无结果（downtown）"));
                ui.label(RichText::new(reason).color(p.text));
                let mut meta = vec![
                    "仅统计游戏实际呈现帧（不含生成帧）。".to_owned(),
                    profile.clone(),
                    format!("日志 {log_name}"),
                ];
                if let Some(save) = save_id.as_deref().filter(|s| !s.is_empty()) {
                    meta.push(format!("存档 {save}"));
                }
                w::muted(ui, p, meta.join(" · "));
                if *frame_gen_seen {
                    w::muted(
                        ui,
                        p,
                        "提示：退出前日志中出现了帧生成记录；生成帧未计入。",
                    );
                }
                if w::text_button(ui, "关闭").clicked() {
                    app.benchmark.dismiss();
                }
            }
            Outcome::Interrupted {
                reason,
                last_phase,
                save_id,
                profile,
                log_name,
                frame_gen_seen,
                ..
            } => {
                ui.label(theme::strong("基准测试已中断：downtown"));
                w::muted(ui, p, format!("停止阶段：{}", last_phase.label()));
                ui.label(RichText::new(reason).color(p.text));
                let mut meta = vec![profile.clone(), format!("日志 {log_name}")];
                if let Some(save) = save_id.as_deref().filter(|s| !s.is_empty()) {
                    meta.push(format!("存档 {save}"));
                }
                w::muted(ui, p, meta.join(" · "));
                if *frame_gen_seen {
                    w::muted(
                        ui,
                        p,
                        "提示：退出前日志中出现了帧生成记录；生成帧未计入。",
                    );
                }
                ui.horizontal_wrapped(|ui| {
                    if w::text_button(ui, "收集日志").clicked() {
                        app.run_action(Action::CollectLogs);
                    }
                    if w::text_button(ui, "关闭").clicked() {
                        app.benchmark.dismiss();
                    }
                });
            }
        }
    });
}

fn statistics(ui: &mut Ui, app: &mut App, p: &Palette) {
    w::heading(ui, p, "统计数据");
    ui.columns(3, |cols| {
        let fps = app
            .stats
            .average_fps()
            .map_or("—".to_owned(), |f| format!("{f:.0}"));
        w::stat(&mut cols[0], p, "平均帧率", &fps);
        w::stat(
            &mut cols[1],
            p,
            "最长单次游玩",
            &app.stats
                .longest()
                .map_or("—".to_owned(), timefmt::duration),
        );
        w::stat(
            &mut cols[2],
            p,
            "游玩次数",
            &app.stats.count().to_string(),
        );
    });
    if let Some(last) = app.last_session.clone() {
        ui.horizontal_wrapped(|ui| {
            w::muted(
                ui,
                p,
                format!(
                    "上次运行：{}，3D 场景平均 {} FPS。",
                    timefmt::span(last.seconds),
                    last.average_fps
                        .map_or("未测量".to_owned(), |f| format!("{f:.1}"))
                ),
            );
            if w::text_button(ui, "复制运行摘要")
                .on_hover_text("纯文本结果，便于与其他配置对比")
                .clicked()
            {
                ui.ctx().copy_text(crate::core::stats::result_card(
                    &last,
                    &app.gpu.summary(),
                    &game_title(app),
                ));
            }
        });
    }
}

/// As many achievement cards as fit in one row; the rest is behind "View all".
fn achievement_strip(ui: &mut Ui, app: &mut App, p: &Palette) {
    ui.add_space(16.0);
    ui.horizontal(|ui| {
        ui.label(
            theme::strong("成就")
                .size(12.0)
                .color(p.text_muted)
                .extra_letter_spacing(0.8),
        );
        if !app.achievements.is_empty() {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if w::text_button(ui, "查看全部 ›")
                    .on_hover_text("打开“成就”页面")
                    .clicked()
                {
                    app.run_action(Action::Go(Page::Achievements));
                }
            });
        }
    });
    ui.separator();
    if app.achievements.is_empty() {
        w::muted(
            ui,
            p,
            "暂无记录。游玩过程中 LARP 写入进度后会显示在这里。",
        );
        return;
    }
    let gap = ui.spacing().item_spacing.x;
    let avail = ui.available_width();
    let fit = (((avail + gap) / (220.0 + gap)).floor() as usize)
        .clamp(1, 6)
        .min(app.achievements.len());
    // 26: a card's own padding and outline.
    let inner = (avail - gap * (fit as f32 - 1.0)) / fit as f32 - 26.0;
    ui.horizontal(|ui| {
        for a in app.achievements.iter().take(fit) {
            w::card(ui, p, |ui| {
                ui.set_width(inner);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.add(egui::Label::new(theme::strong(a.title())).truncate());
                    // The same height whether it is a bar or a word, so the cards line up.
                    ui.allocate_ui_with_layout(
                        Vec2::new(inner, 18.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            if a.unlocked() {
                                w::muted(ui, p, "已解锁 ✔");
                            } else {
                                w::progress(
                                    ui,
                                    p,
                                    f32::from(a.percent) / 100.0,
                                    (inner - 56.0).max(40.0),
                                );
                                w::muted(ui, p, format!("{} %", a.percent));
                            }
                        },
                    );
                });
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn playtime_cache_avoids_repeated_profile_reads_for_one_second() {
        let ctx = egui::Context::default();
        let start = Instant::now();
        let reads = Cell::new(0u32);

        let first = cached_playtime(&ctx, start, || {
            reads.set(reads.get() + 1);
            120
        });
        let cached = cached_playtime(&ctx, start + Duration::from_millis(999), || {
            reads.set(reads.get() + 1);
            999
        });
        let refreshed = cached_playtime(&ctx, start + Duration::from_secs(1), || {
            reads.set(reads.get() + 1);
            180
        });

        assert_eq!(first, 120);
        assert_eq!(cached, 120);
        assert_eq!(refreshed, 180);
        assert_eq!(reads.get(), 2);
    }

    /// Else an idle launcher would wake up and read every file once a second.
    #[test]
    fn only_a_stored_playtime_asks_for_a_redraw() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};

        let ctx = egui::Context::default();
        let asked = Arc::new(AtomicUsize::new(0));
        let count = asked.clone();
        ctx.set_request_repaint_callback(move |_| {
            count.fetch_add(1, Ordering::Relaxed);
        });
        let start = Instant::now();

        cached_playtime(&ctx, start, || 120);
        assert_eq!(asked.load(Ordering::Relaxed), 0);
        cached_playtime(&ctx, start + Duration::from_millis(400), || unreachable!());
        assert_eq!(asked.load(Ordering::Relaxed), 1);
    }
}
