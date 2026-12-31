// SPDX-License-Identifier: GPL-3.0-or-later
//! Settings, as one grid: a label column with the explanation under each label, and
//! the control to its right. Jump links at the top lead to the sections.

use super::{folder_rows, recommend};
use crate::core::Os;
use crate::core::config::{Theme, WhilePlaying};
use crate::core::large_pages::{Change, Choice, ENV_MIMALLOC_LARGE_PAGES, LEAST_RAM_GB, LargePageStatus};
use crate::core::larp::InputPreset;
use crate::core::settings_schema::{self, Kind, Setting};
use crate::core::shaderheap;
use crate::core::timefmt;
use crate::ui::app::sync::Dialog;
use crate::ui::app::{Action, App, Confirm, NoticeKind, Pick, SAVES_SECTION, SYNC_SECTION};
use crate::ui::theme::Palette;
use crate::ui::widgets::{self as w, CONTROL_WIDTH};
use eframe::egui::{self, Align, CornerRadius, Key, Stroke, StrokeKind, Ui};

const TEXT_SIZES: [u32; 8] = [80, 90, 100, 110, 125, 150, 175, 200];

/// How long Settings keeps scrolling to a setting found by search, and how long the
/// outline around it stays.
const FIND_SCROLL: std::time::Duration = std::time::Duration::from_millis(350);
const FIND_MARK: std::time::Duration = std::time::Duration::from_secs(4);
/// The longest a jump to a section takes to scroll.
const JUMP_TIME: std::time::Duration = std::time::Duration::from_millis(700);

const LOOK: &str = "外观与辅助功能";
const GAME: &str = crate::ui::app::FOLDERS_SECTION;
const SAVES: &str = SAVES_SECTION;
const SYNC: &str = SYNC_SECTION;
const SOURCES: &str = "版本来源";
const DISCORD: &str = "Discord 动态状态";
const LAUNCHER: &str = "启动器更新";

/// Rich presence needs an application ID, and LarpCity has none to give. The section is
/// there only for a player who has set one.
fn shows_discord(app: &App) -> bool {
    app.cfg.discord_presence || !app.cfg.discord_client_id.is_empty()
}

/// The short name of a section on its jump link.
fn short(section: &'static str) -> &'static str {
    match section {
        LOOK => "外观",
        GAME => "游戏与文件夹",
        settings_schema::GROUP_UPSCALING => "超分辨率",
        settings_schema::GROUP_MODS => "模组与安全",
        settings_schema::GROUP_CONTROLS => "操控",
        SAVES => "存档",
        SYNC => "存档同步",
        SOURCES => "来源",
        DISCORD => "Discord",
        LAUNCHER => "启动器更新",
        other => other,
    }
}

/// A section title that a jump link can scroll to.
fn section(ui: &mut Ui, app: &mut App, p: &Palette, name: &'static str) {
    let resp = w::heading(ui, p, name);
    if app.jump_to == Some(name) {
        // A little air between the links and the title.
        ui.scroll_to_rect(resp.rect.expand2(egui::vec2(0.0, 12.0)), Some(Align::TOP));
    }
    // For the mark on the jump links: the section in view is the last one whose
    // title has passed the upper third of the page.
    let view = ui.clip_rect();
    if resp.rect.top() <= view.top() + view.height() * 0.35 {
        app.section_seen = Some(name);
    }
    // The short sections at the end never get that far up, so one chosen by its
    // link keeps the mark for as long as its title is on screen.
    if app.section_pick == Some(name)
        && !view.intersects(resp.rect)
        && app.jump_asked.elapsed() > JUMP_TIME
    {
        app.section_pick = None;
    }
}

/// An on/off row of the grid: the switch says "On" or "Off" beside it.
fn switch_row(ui: &mut Ui, p: &Palette, label: &str, help: &str, value: &mut bool) -> bool {
    w::field(ui, p, label, "", help, "", |ui, _| {
        let caption = if *value { "开" } else { "关" };
        w::toggle(ui, p, value, label, caption).changed()
    })
    .1
}

/// A text row of the grid. `true` when the field was left, which is when it is saved.
fn text_row(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    help: &str,
    hint: &str,
    text: &mut String,
) -> bool {
    w::field(ui, p, label, "", help, "", |ui, id| {
        ui.add(w::edit(text, CONTROL_WIDTH).hint_text(w::hint(p, hint)))
            .labelled_by(id)
            .lost_focus()
    })
    .1
}

fn setting_row(ui: &mut Ui, app: &mut App, p: &Palette, setting: &'static Setting) {
    let current = app.setting_value(setting);
    // A switch LARP's Linux start script does not pass on is shown, switched off,
    // with the reason in place of its explanation.
    let unused = app.setting_unused(setting);
    let tag = match (unused, setting.experimental) {
        (Some(_), _) => "[Linux 不可用]",
        (None, true) => "[实验性]",
        (None, false) => "",
    };
    // The name of the line in the file is for those who edit by hand: it is in the tooltip.
    let tip = match app.in_game_file(setting) {
        Some(at) => format!(
            "{} 在 {} 中（F10 菜单也保存在此）；{} 中的 {} 行会覆盖它（LARP 默认值：{}）",
            at.key,
            at.store.file_name(),
            setting.key,
            app.variables_file(),
            setting.default
        ),
        None => format!("{}（LARP 默认值：{}）", setting.key, setting.default),
    };
    let overruled = app.setting_overruled(setting);
    let help = match setting.other_shape(current.as_deref(), app.monitor) {
        Some(note) => format!("{} {note}", setting.help),
        None => setting.help.to_owned(),
    };
    let (resp, ()) = w::field(
        ui,
        p,
        setting.label,
        tag,
        overruled
            .as_deref()
            .or_else(|| app.setting_held(setting))
            .or(unused)
            .unwrap_or(&help),
        &tip,
        |ui, label| {
            if unused.is_some() {
                ui.disable();
            }
            match setting.kind {
                Kind::Choice(options) => {
                    let mut pick: Option<Option<&str>> = None;
                    egui::ComboBox::from_id_salt(setting.key)
                        .width(CONTROL_WIDTH)
                        .selected_text(setting.describe(current.as_deref()))
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(
                                    current.is_none(),
                                    format!("默认（{}）", setting.default),
                                )
                                .clicked()
                            {
                                pick = Some(None);
                            }
                            for (value, text) in options {
                                if ui
                                    .selectable_label(
                                        current.as_deref().map(|v| setting.full_name(v))
                                            == Some(*value),
                                        *text,
                                    )
                                    .clicked()
                                {
                                    pick = Some(Some(*value));
                                }
                            }
                        })
                        .response
                        .labelled_by(label);
                    if let Some(value) = pick {
                        app.set_setting(setting, value);
                    }
                }
                Kind::Text { hint, .. } => {
                    ui.horizontal(|ui| {
                        let text = app
                            .edits
                            .entry(setting.key)
                            .or_insert_with(|| current.clone().unwrap_or_default());
                        let edit = ui
                            .add(w::edit(text, CONTROL_WIDTH - 148.0).hint_text(w::hint(p, hint)))
                            .labelled_by(label);
                        let entered = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                        let value = text.trim().to_owned();
                        if ui.button("应用").clicked() || entered {
                            app.set_setting(setting, (!value.is_empty()).then_some(value.as_str()));
                        }
                        if current.is_some()
                            && w::text_button(ui, "默认")
                                .on_hover_text(format!(
                                    "移除该行，LARP 将使用默认值 {}",
                                    setting.default
                                ))
                                .clicked()
                        {
                            app.set_setting(setting, None);
                            app.edits.remove(setting.key);
                        }
                    });
                }
            }
        },
    );
    if app.scroll_to == Some(setting.key) {
        // The first frames of a page are still settling: scroll until they have.
        if app.scroll_asked.elapsed() < FIND_SCROLL {
            resp.scroll_to_me(Some(Align::Center));
        }
        ui.painter().rect_stroke(
            resp.rect.expand(4.0),
            CornerRadius::same(8),
            Stroke::new(2.0_f32, p.accent_text),
            StrokeKind::Outside,
        );
    }
}

/// The page's title and the links to its sections. They stay in place above the
/// scrolling part, and the link of the section in view is marked.
pub fn links(ui: &mut Ui, app: &mut App, p: &Palette) {
    let strip = egui::Frame::new()
        .inner_margin(egui::Margin {
            left: 24,
            right: 24,
            top: 16,
            bottom: 8,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // A low window keeps the links only; the tab above already says "Settings".
            if ui.ctx().content_rect().height() >= 520.0 {
                ui.heading("设置");
            }
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                let mut sections = vec![LOOK, GAME];
                sections.extend(settings_schema::groups().iter().copied());
                sections.extend([SAVES, SYNC, SOURCES]);
                sections.extend(shows_discord(app).then_some(DISCORD));
                sections.extend(app.own_update_address.then_some(LAUNCHER));
                let current = app.section_in_view.unwrap_or(LOOK);
                for name in sections {
                    if w::nav_tab(ui, p, current == name, "", short(name), short(name))
                        .on_hover_text(format!("转到{name}"))
                        .clicked()
                    {
                        app.jump_to = Some(name);
                        app.jump_asked = std::time::Instant::now();
                        app.section_pick = Some(name);
                    }
                }
            });
        });
    let edge = strip.response.rect;
    ui.painter().hline(
        edge.x_range(),
        edge.bottom(),
        Stroke::new(1.0_f32, p.border.gamma_multiply(0.35)),
    );
    if app.scroll_to.is_some() {
        app.section_pick = None;
    }
}

pub fn page(ui: &mut Ui, app: &mut App, p: &Palette) {
    let groups = settings_schema::groups();

    recommend::row(ui, app, p);
    section(ui, app, p, LOOK);
    w::field(ui, p, "外观", "", "", "", |ui, _| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            for (look, name) in [(Theme::Dark, "深色"), (Theme::Light, "浅色")] {
                if ui.radio_value(&mut app.cfg.theme, look, name).changed() {
                    app.save_cfg();
                }
            }
        });
    });
    w::field(
        ui,
        p,
        "文字大小",
        "",
        "缩放整个窗口。",
        "",
        |ui, label| {
            let now = (app.cfg.text_scale * 100.0).round() as u32;
            egui::ComboBox::from_id_salt("text-size")
                .width(CONTROL_WIDTH)
                .selected_text(format!("{now} %"))
                .show_ui(ui, |ui| {
                    for size in TEXT_SIZES {
                        if ui
                            .selectable_label(now == size, format!("{size} %"))
                            .clicked()
                        {
                            app.cfg.text_scale = size as f32 / 100.0;
                            ui.ctx().set_zoom_factor(app.cfg.text_scale);
                            app.save_cfg();
                        }
                    }
                })
                .response
                .labelled_by(label);
        },
    );
    if switch_row(
        ui,
        p,
        "减少动画",
        "关闭界面动画。",
        &mut app.cfg.reduced_motion,
    ) {
        app.save_cfg();
    }
    if switch_row(
        ui,
        p,
        "使用系统标题栏",
        "下次启动时生效。",
        &mut app.cfg.system_title_bar,
    ) {
        app.save_cfg();
    }
    w::field(
        ui,
        p,
        "横幅图片",
        "",
        "主页顶部的图片。只记录其路径，不会复制文件。",
        "",
        |ui, _| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("更换横幅图片…").clicked() {
                    app.pick_folder(Pick::Banner);
                }
                if app.cfg.banner.is_empty() {
                    w::muted(ui, p, "游戏自带的图片");
                } else {
                    if w::text_button(ui, "使用游戏自带的图片").clicked() {
                        app.cfg.banner.clear();
                        app.save_cfg();
                    }
                    w::muted(ui, p, app.cfg.banner.clone());
                }
            });
        },
    );

    section(ui, app, p, GAME);
    w::field(
        ui,
        p,
        "游戏文件夹",
        "",
        "包含 appxmanifest.xml 和游戏可执行文件的文件夹。",
        "",
        |ui, label| {
            ui.horizontal_wrapped(|ui| {
                // The end of a path is the telling part: the field takes the room
                // there is, and the whole path is in its tooltip.
                let width = (ui.available_width() - 184.0).clamp(CONTROL_WIDTH, 640.0);
                let edit = ui
                    .add(
                        w::edit(&mut app.path_input, width)
                            .hint_text(w::hint(p, crate::core::game::example_dir(app.os))),
                    )
                    .labelled_by(label);
                if !app.path_input.is_empty() {
                    edit.on_hover_text(app.path_input.clone());
                }
                if ui.button("应用").clicked() {
                    let dir = app.path_input.clone();
                    if app.choose_game_dir(&dir) {
                        app.notify(NoticeKind::Success, "游戏文件夹已设置。");
                    } else if let Some(e) = app.onboarding_error.take() {
                        app.notify(NoticeKind::Error, e);
                    }
                }
                if ui.button("浏览…").clicked() {
                    app.pick_folder(Pick::Game);
                }
            });
        },
    );
    super::verify::settings_row(ui, app, p);
    folder_rows(ui, app, p);
    ui.add_space(8.0);
    super::carry::settings_row(ui, app, p);
    super::disk::settings_row(ui, app, p);
    w::field(
        ui,
        p,
        "Larp 文件夹",
        "",
        "LARP 本体的安装位置。",
        "",
        |ui, _| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("打开").clicked() {
                    app.run_action(Action::OpenLarp);
                }
                if ui.button("使用其他 Larp 文件夹…").clicked() {
                    app.pick_folder(Pick::LarpRoot);
                }
                w::muted(ui, p, app.larp_root().display().to_string());
            });
        },
    );
    let own = app.variables_file();
    let help = match app.os {
        Os::Windows => {
            "用于填写此处没有对应行、由你自定义的 LARP_ 变量。游戏读取的是 user.env，而不是仅作示例的 user.example.env。写入的内容会在下次启动时生效。"
        }
        Os::Linux => {
            "用于填写此处没有对应行、由你自定义的 LARP_ 变量。写入的内容会在下次启动时生效。"
        }
    };
    w::field(ui, p, "自定义设置文件", "", help, "", |ui, _| {
        if ui
            .button(format!("打开 {own}"))
            .on_hover_text("在文本编辑器中打开；若文件不存在则先创建")
            .clicked()
        {
            app.run_action(Action::OpenVariables);
        }
    });
    if switch_row(
        ui,
        p,
        "保留游戏开场动画",
        "关闭后每次启动都会跳过。",
        &mut app.cfg.keep_intro,
    ) {
        app.save_cfg();
    }
    w::field(
        ui,
        p,
        "游戏运行时",
        "",
        "最小化后的启动器会在游戏结束时恢复。它不会被关闭，因为它要记录本次游玩时长，并在游戏崩溃时通知你。",
        "",
        |ui, _| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                for (choice, name) in [
                    (WhilePlaying::KeepOpen, "保持启动器打开"),
                    (WhilePlaying::Minimise, "最小化启动器"),
                ] {
                    if ui
                        .radio_value(&mut app.cfg.while_playing, choice, name)
                        .changed()
                    {
                        app.save_cfg();
                    }
                }
            });
        },
    );
    w::field(
        ui,
        p,
        "初始引导",
        "",
        "首次启动的各个步骤：游戏文件夹、电脑检查、推荐设置和外观。除非在其中另作选择，否则现有内容保持不变。",
        "",
        |ui, _| {
            if ui.button("重新运行引导").clicked() {
                app.run_setup_again();
            }
        },
    );
    if let Some(line) = app.shader_heap_line() {
        w::field(
            ui,
            p,
            "NVIDIA 着色器堆",
            "",
            "显卡驱动为已编译的着色器预留的内存。这是驱动针对 larp.exe 的设置，只需设置一次，且只能由管理员操作。",
            "",
            |ui, _| {
                ui.label(line);
                let size = app.shader_heap_to_set();
                ui.horizontal_wrapped(|ui| {
                    if let Some(mb) = size {
                        if ui.button("复制命令").clicked() {
                            ui.ctx()
                                .copy_text(shaderheap::command(&app.larp_exe(), mb));
                            app.notify(NoticeKind::Success, "命令已复制。");
                        }
                    }
                    if ui.add_enabled(!app.shader_heap_pending(), egui::Button::new("重新检测")).clicked() {
                        app.read_shader_heap();
                    }
                });
                if let Some(mb) = size {
                    // Without the folder: it can have the player's name in it.
                    w::muted(ui, p, format!("…\\larp.exe nv-profile --mb {mb}"));
                    w::muted(ui, p, "右键单击“开始”，选择“终端（管理员）”或“PowerShell（管理员）”，粘贴命令后按回车。该设置从下次启动游戏起生效。");
                }
            },
        );
    }
    if let Some(choice) = app.large_pages_choice() {
        w::field(
            ui,
            p,
            "大页内存",
            "",
            "Windows 可以按 2 MB 而非 4 KB 的块把游戏专用内存交给它，从而减轻处理器的负担。游戏会一次申请 1 GB 及以上的内存，Windows 无法将其移到页面文件，并且在关闭游戏前这部分内存不会释放给其他程序。",
            "",
            |ui, _| large_pages_field(ui, p, app, choice),
        );
    }
    w::field(
        ui,
        p,
        "输入预设",
        if app.input_presets_used() {
            ""
        } else {
            "[Linux 不可用]"
        },
        if app.input_presets_used() {
            "设置与 LARP 自带的键盘和手柄启动脚本相同的开关。"
        } else {
            settings_schema::NOT_ON_LINUX
        },
        "",
        |ui, label| {
            if !app.input_presets_used() {
                ui.disable();
            }
            let now = InputPreset::detect(&app.env);
            egui::ComboBox::from_id_salt("input-preset")
                .width(CONTROL_WIDTH)
                .selected_text(now.map_or("自定义（手动设置）", InputPreset::label))
                .show_ui(ui, |ui| {
                    for preset in InputPreset::ALL {
                        if ui
                            .selectable_label(now == Some(preset), preset.label())
                            .clicked()
                        {
                            app.apply_input_preset(preset);
                        }
                    }
                })
                .response
                .labelled_by(label);
        },
    );

    let unreadable = app.unreadable.iter().map(|(_, why)| why.clone());
    let game_files = app.game_settings.iter().flat_map(|g| g.problems());
    for why in unreadable.chain(game_files).collect::<Vec<_>>() {
        ui.label(egui::RichText::new(format!("问题：{why}")).color(p.danger));
    }
    // Lines from before the launcher wrote to F10's own files, or written by hand:
    // they are moved only when the player says so.
    let fixed = app.fixed_by_variables();
    if !fixed.is_empty() {
        let names: Vec<&str> = fixed.iter().map(|(s, _)| s.label).collect();
        ui.add_space(8.0);
        ui.label(format!(
            "提示：F10 菜单无法更改 {}，因为它由 {} 设定。",
            names.join(", "),
            app.variables_file()
        ));
        if ui
            .button("允许 F10 菜单也更改这些设置")
            .on_hover_text(format!(
                "保留当前值，并将其从 {} 移至 F10 菜单写入的文件",
                app.variables_file()
            ))
            .clicked()
        {
            app.free_for_f10();
        }
    }
    for group in groups {
        section(ui, app, p, group);
        let settings: Vec<&'static Setting> = settings_schema::SETTINGS
            .iter()
            .filter(|s| s.group == group)
            .collect();
        // A file the launcher must not write (controls.ini before the game made one)
        // shows why, with its rows disabled.
        let blocked = app.write_blocked(settings[0].target);
        if let Some(why) = &blocked {
            w::muted(ui, p, format!("提示：{why}"));
            ui.add_space(8.0);
        }
        ui.add_enabled_ui(blocked.is_none(), |ui| {
            for setting in settings {
                setting_row(ui, app, p, setting);
            }
        });
    }
    // The mark around a setting found by search goes away by itself.
    if app.scroll_to.is_some() {
        if app.scroll_asked.elapsed() > FIND_MARK {
            app.scroll_to = None;
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(100));
    }
    ui.horizontal_wrapped(|ui| {
        if ui.button("将 LARP 设置恢复为默认值").clicked() {
            app.confirm = Some(Confirm::ResetSettings);
        }
        w::muted(
            ui,
            p,
            "只重置本页管理的内容（包括 F10 菜单文件中的对应项）；这些文件里的其他内容（包括按键绑定）都会保留。",
        );
    });

    section(ui, app, p, SAVES);
    w::field(
        ui,
        p,
        "备份存档",
        "",
        "将所有存档配置的 saves 和 storage 文件夹打包为 zip。名称可选。",
        "",
        |ui, _| {
            ui.horizontal_wrapped(|ui| {
                w::labelled_edit(ui, p, "名称", &mut app.backup_label, "before-update", 160.0);
                if ui.button("立即备份存档").clicked() {
                    app.backup_saves();
                }
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button("打开存档文件夹").clicked() {
                    app.run_action(Action::OpenSaves);
                }
                if ui.button("打开备份文件夹").clicked() {
                    let dir = app.dirs.save_backups();
                    app.open_folder(&dir);
                }
            });
        },
    );
    if switch_row(
        ui,
        p,
        "自动复制存档",
        "游戏启动前和关闭后，如果存档有变化就会自动复制。最多保留最新的 10 份此类副本。你手动创建的备份永远不会被删除。",
        &mut app.cfg.auto_save_copies,
    ) {
        app.save_cfg();
    }
    if !app.copies.status.text.is_empty() {
        w::muted(ui, p, app.copies.status.text.clone());
    }
    w::field(
        ui,
        p,
        "导入现有存档",
        "",
        "将另一个 Larp 文件夹（或采用相同存档结构的其他程序）的存档复制到当前文件夹。你会先看到找到的内容，当前存档会先备份，原文件夹不会被修改。",
        "",
        |ui, label| {
            ui.horizontal_wrapped(|ui| {
                let edit = ui
                    .add(
                        w::edit(&mut app.old_saves_input, CONTROL_WIDTH)
                            .hint_text(w::hint(p, "旧 Larp 文件夹，或其 data 文件夹")),
                    )
                    .labelled_by(label);
                let entered = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if (ui.button("查找存档").clicked() || entered)
                    && !app.old_saves_input.trim().is_empty()
                {
                    let dir = app.old_saves_input.clone();
                    app.look_for_old_saves(&dir);
                }
                if ui.button("选择文件夹…").clicked() {
                    app.pick_folder(Pick::OldSaves);
                }
            });
            w::muted(
                ui,
                p,
                format!("LARP 将存档保存在 {}", app.saves_folder().display()),
            );
        },
    );
    if app.backups.is_empty() {
        w::muted(ui, p, "还没有备份。");
    }
    let mut restore = None;
    let mut keep = None;
    // The launcher's own copies must not push the player's out of the list.
    let (own, mine): (Vec<_>, Vec<_>) =
        app.backups.iter().partition(|b| app.copies.names.contains(&b.name));
    let mine = mine.into_iter().take(12).map(|b| (b, false));
    for (b, automatic) in mine.chain(own.into_iter().map(|b| (b, true))) {
        ui.horizontal_wrapped(|ui| {
            ui.label(&b.name);
            w::muted(
                ui,
                p,
                format!(
                    "{} · {}",
                    timefmt::date_time(b.modified_unix),
                    timefmt::size(b.size)
                ),
            );
            if ui
                .button("恢复")
                .on_hover_text(format!("恢复 {}", b.name))
                .clicked()
            {
                restore = Some(b.path.clone());
            }
            if automatic
                && ui
                    .button("保留")
                    .on_hover_text(format!("永不删除 {} 来为更新的副本腾出空间", b.name))
                    .clicked()
            {
                keep = Some(b.name.clone());
            }
        });
    }
    if let Some(name) = keep {
        app.keep_copy(&name);
    }
    if let Some(path) = restore {
        app.confirm = Some(Confirm::RestoreSaves(path));
    }

    section(ui, app, p, SYNC);
    save_sync(ui, app, p);

    section(ui, app, p, SOURCES);
    w::muted(
        ui,
        p,
        "查找 LARP 版本的地址，按顺序尝试。仅使用 https:// 地址，且每个下载都必须与公布的 SHA-256 匹配。",
    );
    ui.add_space(8.0);
    let mut remove = None;
    for (i, s) in app.cfg.sources.iter().enumerate() {
        ui.horizontal_wrapped(|ui| {
            ui.label(s);
            if app.cfg.sources.len() > 1
                && w::text_button(ui, "移除")
                    .on_hover_text(format!("移除 {s}"))
                    .clicked()
            {
                remove = Some(i);
            }
        });
    }
    if let Some(i) = remove {
        app.cfg.sources.remove(i);
        app.save_cfg();
    }
    w::field(ui, p, "添加来源", "", "", "", |ui, label| {
        ui.horizontal_wrapped(|ui| {
            ui.add(
                w::edit(&mut app.source_input, CONTROL_WIDTH)
                    .hint_text(w::hint(p, "https://host/owner/repository")),
            )
            .labelled_by(label);
            if ui.button("添加").clicked() {
                match crate::core::releases::Source::parse(&app.source_input, &app.net) {
                    Ok(src) => {
                        app.cfg.sources.push(src.url);
                        app.source_input.clear();
                        app.save_cfg();
                    }
                    Err(e) => app.notify(NoticeKind::Error, e),
                }
            }
        });
    });
    if switch_row(
        ui,
        p,
        "显示预发布版本",
        "版本页面中会显示候选发布版。",
        &mut app.cfg.show_prereleases,
    ) {
        app.save_cfg();
    }

    if shows_discord(app) {
        discord(ui, app, p);
    }
    if app.own_update_address {
        section(ui, app, p, LAUNCHER);
        if text_row(
            ui,
            p,
            "更新检查地址",
            "启动器只会在有新版本时提示，从不下载或替换自身。留空则不检查。",
            "https://…（留空则关闭）",
            &mut app.cfg.update_url,
        ) {
            app.save_cfg();
        }
    }
    app.jump_to = None;
    let seen = app.section_seen.take();
    let now = app.section_pick.or(seen).or(Some(LOOK));
    if now != app.section_in_view {
        app.section_in_view = now;
        ui.ctx().request_repaint();
    }
}

fn discord(ui: &mut Ui, app: &mut App, p: &Palette) {
    section(ui, app, p, DISCORD);
    let mut save = switch_row(
        ui,
        p,
        "在 Discord 中显示我正在游玩",
        "默认关闭，除非你手动开启。",
        &mut app.cfg.discord_presence,
    );
    ui.add_enabled_ui(app.cfg.discord_presence, |ui| {
        save |= text_row(
            ui,
            p,
            "Discord 应用 ID",
            "动态状态显示在其名下的应用。",
            "数字",
            &mut app.cfg.discord_client_id,
        );
        save |= switch_row(
            ui,
            p,
            "包含游戏标题",
            "读取自你的游戏文件夹。",
            &mut app.cfg.discord_show_title,
        );
    });
    if save {
        app.save_cfg();
    }
}

/// The sync folder, what the last sync did, and what it needs from the player.
fn save_sync(ui: &mut Ui, app: &mut App, p: &Palette) {
    app.find_sync_places();
    w::muted(
        ui,
        p,
        "在另一台电脑上继续游玩。请选择两台电脑都能访问的文件夹：OneDrive、Google Drive、Dropbox、Syncthing、网络共享或 U 盘。按“开始游戏”时会导入较新的存档，游戏关闭后会发送本机存档。启动器不为此提供服务器或账号。设置、按键和游戏文件不会发送。",
    );
    ui.add_space(8.0);
    let on = app.sync_on();
    w::field(
        ui,
        p,
        "同步文件夹",
        "",
        "快照会保存在其中的“LarpCity saves”文件夹。请在另一台电脑上选择同一个文件夹。",
        "",
        |ui, label| {
            if on {
                ui.label(app.cfg.sync_folder.as_str());
                ui.horizontal_wrapped(|ui| {
                    if ui.button("打开同步文件夹").clicked() {
                        let dir = std::path::PathBuf::from(&app.cfg.sync_folder);
                        app.open_sync_folder(&dir);
                    }
                    if ui.button("使用其他同步文件夹…").clicked() {
                        app.pick_folder(Pick::SyncFolder);
                    }
                    if ui.button("关闭存档同步").clicked() {
                        app.sync_off();
                    }
                });
                return;
            }
            w::muted(ui, p, "关");
            let places = app.sync.places.clone();
            for place in &places {
                let text = format!("使用 {}：{}", place.name, place.dir.display());
                if ui.button(text).clicked() {
                    app.choose_sync_folder(&place.dir.to_string_lossy());
                }
            }
            ui.horizontal_wrapped(|ui| {
                let edit = ui
                    .add(
                        w::edit(&mut app.sync.folder_input, CONTROL_WIDTH)
                            .hint_text(w::hint(p, "两台电脑都能访问的文件夹")),
                    )
                    .labelled_by(label);
                let entered = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if (ui.button("使用此文件夹").clicked() || entered)
                    && !app.sync.folder_input.trim().is_empty()
                {
                    let dir = app.sync.folder_input.clone();
                    app.choose_sync_folder(&dir);
                }
                if ui.button("选择同步文件夹…").clicked() {
                    app.pick_folder(Pick::SyncFolder);
                }
            });
        },
    );
    if on {
        w::field(ui, p, "状态", "", "", "", |ui, _| {
            match &app.sync.last {
                Some(last) => {
                    let from = if last.this_pc {
                        "本机".to_owned()
                    } else {
                        last.pc_name.clone()
                    };
                    ui.label(format!(
                        "上次同步：{}，存档来自 {from}。",
                        timefmt::date_time(last.unix)
                    ));
                }
                None => {
                    ui.label("尚未同步。");
                }
            }
            let status = app.sync.status.clone();
            if app.sync.busy() {
                w::muted(ui, p, "正在同步…");
            } else if status.problem {
                ui.label(egui::RichText::new(format!("提示：{}", status.text)).color(p.danger));
            } else if !status.text.is_empty() {
                w::muted(ui, p, status.text);
            }
            ui.horizontal_wrapped(|ui| {
                let idle = !app.sync.busy() && app.running.is_none();
                if ui
                    .add_enabled(idle, egui::Button::new("立即同步"))
                    .on_disabled_hover_text("游戏关闭后会同步存档")
                    .clicked()
                {
                    app.sync_now();
                }
                if app.sync.question.is_some() && idle {
                    let choose = ui.button("选择存档…");
                    if choose.clicked() {
                        app.sync.dialog = Some(Dialog::Choose { starting: false });
                    }
                }
            });
        });
    }
    let hint = app.sync_pc_name();
    w::field(
        ui,
        p,
        "本机名称",
        "",
        "显示在另一台电脑上该存档旁。",
        "",
        |ui, label| {
            let edit = ui
                .add(
                    w::edit(&mut app.cfg.sync_pc_name, CONTROL_WIDTH)
                        .char_limit(crate::core::savesync::store::MAX_NAME)
                        .hint_text(w::hint(p, &hint)),
                )
                .labelled_by(label);
            if edit.lost_focus() {
                app.save_cfg();
            }
        },
    );
}

/// What can be done about large pages here, or why there is nothing to do.
fn large_pages_field(ui: &mut Ui, p: &Palette, app: &mut App, choice: Choice) {
    let waiting = app.large_pages.pending;
    // Also where the pages can't be used now: the right stays with the account until it is taken.
    let has_right = app.large_pages.status == LargePageStatus::Available;
    let mut asked = None;
    let mut button = |ui: &mut Ui, change, text: &str| {
        let text = if waiting { "正在等待 Windows…" } else { text };
        if ui.add_enabled(!waiting, egui::Button::new(text)).clicked() {
            asked = Some(change);
        }
    };
    // Windows tells the launcher of a change only after the next sign-in.
    match app.large_pages.changed {
        Some(Change::Grant) => {
            ui.label("下次登录 Windows 后开启。");
            button(ui, Change::Remove, "收回权限");
        }
        Some(Change::Remove) => {
            ui.label("已关闭。下次登录 Windows 后该权限将被收回。");
        }
        None => match choice {
            Choice::SetByHand(value) => {
                ui.label(format!("已在 user.env 或 Windows 中手动将 {ENV_MIMALLOC_LARGE_PAGES} 设为 \"{value}\"，以此设置为准。"));
                if has_right {
                    button(ui, Change::Remove, "从此账户收回权限");
                }
            }
            Choice::TooLittleMemory(gb) => {
                ui.label(format!("已关闭。此电脑有 {gb} GB 内存，而大页内存至少需要 {LEAST_RAM_GB} GB。"));
                if has_right {
                    button(ui, Change::Remove, "从此账户收回权限");
                }
            }
            Choice::AdministratorAccount => {
                ui.label("已关闭。此 Windows 账户是管理员账户，Windows 不允许此类账户的程序使用大页内存，因此这里无需设置。");
            }
            Choice::Unknown => {
                ui.label("已关闭。Windows 未说明此账户能否使用大页内存。");
            }
            Choice::NeedsRight => {
                ui.label("已关闭。此 Windows 账户需要先获得“锁定内存页”权限。");
                button(ui, Change::Grant, "授予此账户权限");
                w::muted(ui, p, "Windows 会请求管理员授权。此后，下次登录起，此账户的所有程序都可以为自己保留内存，直到你在这里收回权限。");
            }
            Choice::Ready => {
                if w::toggle(ui, p, &mut app.cfg.large_pages, "使用大页内存", "从下次启动游戏起生效").changed() {
                    app.save_cfg();
                }
                button(ui, Change::Remove, "从此账户收回权限");
            }
        },
    }
    if let Some(change) = asked {
        app.change_large_pages(change);
    }
}
