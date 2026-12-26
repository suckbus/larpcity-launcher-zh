// SPDX-License-Identifier: GPL-3.0-or-later
//! Mods, Achievements, Console, Versions and About.

use crate::core::mods::Place;
use crate::core::releases::Kind as AssetKind;
use crate::core::settings_schema::Setting;
use crate::core::{achievements as progress, catalog, install, timefmt};
use crate::ui::app::{Action, App, Confirm, ModsTab, NoticeKind, Pick};
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::{self as w, Art};
use eframe::egui::{
    self, Align, CornerRadius, Layout, RichText, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
    WidgetType,
};

pub fn mods(ui: &mut Ui, app: &mut App, p: &Palette) {
    ui.heading("模组");
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        for (tab, text, name) in [
            (ModsTab::Installed, "已安装", "已安装的模组"),
            (ModsTab::Browse, "浏览模组", "浏览模组"),
        ] {
            if w::nav_tab(ui, p, app.mods_tab == tab, "", text, name).clicked() {
                app.mods_tab = tab;
            }
        }
    });
    ui.add_space(8.0);
    match app.mods_tab {
        ModsTab::Installed => installed_mods(ui, app, p),
        ModsTab::Browse => browse_mods(ui, app, p),
    }
}

fn installed_mods(ui: &mut Ui, app: &mut App, p: &Palette) {
    let no_mods = Setting::by_key("LARP_NO_MODS").expect("setting");
    // On Linux LARP's start script does not pass the switch on: it is shown, switched off.
    let no_mods_unused = app.setting_unused(no_mods);
    w::muted(
        ui,
        p,
        format!(
            "LARP 会加载三个文件夹中的 .dll 和 .asi 文件：{}、{} 和 {}。关闭某个模组会将其重命名为 .off 以跳过加载，不会删除任何文件。{}",
            Place::Larp.label(),
            Place::Bin.label(),
            Place::Profile.label(),
            if no_mods_unused.is_none() {
                "“不加载任何模组启动”会让 LARP 跳过这三个文件夹。"
            } else {
                ""
            }
        ),
    );
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button("打开模组文件夹").clicked() {
            app.run_action(Action::OpenMods);
        }
        if ui.button("刷新").clicked() {
            app.reload_files();
        }
        ui.add_space(8.0);
        let mut off = app.setting_value(no_mods).as_deref() == Some("1");
        let name = "不加载任何模组启动";
        let about = no_mods_unused.unwrap_or(
            "写入 LARP_NO_MODS=1：LARP 将不加载这三个文件夹中的任何模组，模组文件保持不变。",
        );
        let changed = ui
            .add_enabled_ui(no_mods_unused.is_none(), |ui| {
                w::toggle(ui, p, &mut off, name, name)
                    .on_hover_text(about)
                    .on_disabled_hover_text(about)
                    .changed()
            })
            .inner;
        if changed {
            app.set_setting(no_mods, off.then_some("1"));
        }
    });
    if let Some(why) = no_mods_unused {
        w::muted(ui, p, format!("不加载任何模组启动：{why}"));
    }
    ui.add_space(4.0);
    // Where a file dropped on the page goes.
    ui.horizontal_wrapped(|ui| {
        w::muted(ui, p, "拖入的文件放入");
        let target = app.drop_target();
        for place in Place::ALL {
            if app.mod_folders.get(place).is_none() {
                continue;
            }
            let selected = target == place;
            let resp = ui
                .radio(selected, place.label())
                .on_hover_text(place.about());
            let name = format!("将拖入的文件添加到 {}", place.label());
            resp.widget_info(move || {
                WidgetInfo::selected(WidgetType::RadioButton, true, selected, &name)
            });
            if resp.clicked() && !selected {
                app.cfg.mods_drop = place;
                app.save_cfg();
            }
        }
    });
    if let Some(hook) = &app.bin_hook {
        ui.add_space(8.0);
        w::card(ui, p, |ui| {
            ui.set_width(ui.available_width());
            ui.label(theme::strong("安装在 bin 文件夹的脚本钩子"));
            w::muted(ui, p, hook.note());
        });
    }
    ui.add_space(8.0);
    let mut toggle = None;
    let mut open = None;
    if app.mods.is_empty() {
        w::card(ui, p, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                ui.label(theme::strong("还没有模组"));
                w::muted(
                    ui,
                    p,
                    "将 .dll 或 .asi 文件拖到这里，或放入模组文件夹。",
                );
                ui.add_space(8.0);
                if ui.button("打开模组文件夹").clicked() {
                    app.run_action(Action::OpenMods);
                }
                ui.add_space(24.0);
            });
        });
    } else {
        // Folder by folder, in the order LARP reads them. A folder without mods is
        // named above and in the choice of where dropped files go; it gets no list.
        for place in Place::ALL {
            let Some(dir) = app.mod_folders.get(place) else {
                continue;
            };
            let rows: Vec<usize> = (0..app.mods.len())
                .filter(|i| app.mods[*i].place == place)
                .collect();
            if rows.is_empty() {
                continue;
            }
            ui.horizontal(|ui| {
                ui.label(theme::strong(place.label()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let resp = w::text_button(ui, "打开文件夹");
                    let name = format!("打开文件夹 {}", place.label());
                    resp.widget_info(move || WidgetInfo::labeled(WidgetType::Button, true, &name));
                    if resp.clicked() {
                        open = Some(dir.to_owned());
                    }
                });
            });
            w::muted(ui, p, place.about());
            // One compact row a mod: the switch with its name, the size on the right.
            w::card(ui, p, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 4.0;
                for (n, i) in rows.iter().enumerate() {
                    let m = &app.mods[*i];
                    if n > 0 {
                        ui.separator();
                    }
                    // Said with its folder where the same name could be in another.
                    let name = if place == Place::Larp {
                        m.name.clone()
                    } else {
                        format!("{}（位于 {}）", m.name, place.label())
                    };
                    ui.horizontal(|ui| {
                        let mut on = m.enabled;
                        if w::toggle(ui, p, &mut on, &name, &m.name).changed() {
                            toggle = Some((*i, on));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            w::muted(ui, p, timefmt::size(m.size));
                        });
                    });
                    if let Some(first) = m.shadowed_by {
                        w::muted(
                            ui,
                            p,
                            format!(
                                "未加载：{} 中有同名文件，LARP 会使用那一个。",
                                first.label()
                            ),
                        );
                    }
                }
            });
            ui.add_space(8.0);
        }
        w::muted(ui, p, "将 .dll 或 .asi 文件拖到此页面即可添加。");
    }
    if let Some((i, on)) = toggle {
        if app.running.is_some() {
            app.notify(NoticeKind::Error, "请先关闭游戏，再更改模组。");
        } else if let Err(e) = crate::core::mods::set_enabled(&app.mods[i], on) {
            app.notify(NoticeKind::Error, e);
        }
        app.reload_files();
    }
    if let Some(dir) = open {
        app.open_folder(&dir);
    }
    // Files held over the window: say what letting go will do.
    if ui.ctx().input(|i| !i.raw.hovered_files.is_empty()) {
        let area = ui.clip_rect().shrink(12.0);
        ui.painter()
            .rect_filled(area, CornerRadius::same(10), p.surface.gamma_multiply(0.92));
        ui.painter().rect_stroke(
            area,
            CornerRadius::same(10),
            Stroke::new(2.0_f32, p.accent_text),
            StrokeKind::Inside,
        );
        ui.painter().text(
            area.center(),
            egui::Align2::CENTER_CENTER,
            format!("松开即可添加到 {}", app.drop_target().label()),
            egui::FontId::new(20.0, theme::bold()),
            p.text,
        );
    }
}

/// Links to mods made by other people. Nothing here downloads or installs anything:
/// a button opens the author's own page in the browser.
fn browse_mods(ui: &mut Ui, app: &mut App, p: &Palette) {
    w::muted(
        ui,
        p,
        "由其他玩家制作的模组。每个按钮都会在浏览器中打开作者自己的页面。启动器不会下载、安装或检查其中任何一个，也没有内置任何模组：安装前请先阅读页面说明，并提前备份存档。",
    );
    let mut open = None;
    for (category, entries) in catalog::built_in().by_category() {
        w::heading(ui, p, category);
        w::card(ui, p, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            for (n, m) in entries.iter().enumerate() {
                if n > 0 {
                    ui.separator();
                }
                ui.horizontal(|ui| {
                    // The button takes its place on the right first; the words wrap in what is left.
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        let resp = ui.button("打开页面").on_hover_text(m.url.as_str());
                        let name = format!("打开页面：{}", m.name);
                        resp.widget_info(move || {
                            WidgetInfo::labeled(WidgetType::Button, true, &name)
                        });
                        if resp.clicked() {
                            open = Some(m.url.clone());
                        }
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(theme::strong(m.name.as_str()));
                                w::muted(ui, p, format!("作者：{}", m.author));
                            });
                            ui.label(m.about.as_str());
                            let mut facts = format!("许可协议：{}。", m.licence);
                            if !m.needs.is_empty() {
                                facts.push_str(&format!(" 需要 {}。", m.needs));
                            }
                            w::muted(ui, p, facts);
                            if !m.note.is_empty() {
                                w::muted(ui, p, format!("说明：{}", m.note));
                            }
                        });
                    });
                });
            }
        });
    }
    if let Some(url) = open {
        app.open_url(&url);
    }
}

pub fn achievements(ui: &mut Ui, app: &mut App, art: &mut Art, p: &Palette) {
    ui.heading("成就");
    let (unlocked, total) = progress::summary(&app.achievements);
    w::muted(
        ui,
        p,
        "LARP 在本机记录的进度。启动器不内置任何成就名称或图片：它们来自你提供的成就包文件夹（achievements.json 和图标），否则只显示数字。",
    );
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(theme::strong(format!("已解锁 {unlocked} / {total}")));
        ui.add_space(8.0);
        if ui.button("选择成就包文件夹").clicked() {
            app.pick_folder(Pick::AchievementPack);
        }
        if !app.cfg.achievements_pack.is_empty() {
            if w::text_button(ui, "移除成就包").clicked() {
                app.cfg.achievements_pack.clear();
                app.save_cfg();
                app.reload_files();
            }
            w::muted(ui, p, app.cfg.achievements_pack.clone());
        }
    });
    ui.add_space(8.0);
    if let Some(why) = &app.achievement_names {
        w::card(ui, p, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(theme::strong("名称包未安装"));
            w::muted(ui, p, why.as_str());
        });
        ui.add_space(8.0);
    }
    for a in &app.achievements {
        w::card(ui, p, |ui| {
            // One row of fixed height: everything in it is centred on the same line.
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), 44.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    if let Some(tex) = a
                        .icon
                        .as_ref()
                        .and_then(|path| art.game_image(ui.ctx(), path))
                    {
                        ui.add(
                            egui::Image::new(&tex)
                                .fit_to_exact_size(Vec2::splat(44.0))
                                .corner_radius(CornerRadius::same(8))
                                .alt_text(""),
                        );
                    }
                    match &a.description {
                        Some(d) => {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.add_space(4.0);
                                ui.label(theme::strong(a.title()));
                                w::muted(ui, p, d.clone());
                            });
                        }
                        None => {
                            ui.label(theme::strong(a.title()));
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // The number has a column of its own, to the right of the bar.
                        ui.allocate_ui_with_layout(
                            Vec2::new(96.0, 20.0),
                            Layout::right_to_left(Align::Center),
                            |ui| {
                                ui.set_width(96.0);
                                if a.unlocked() {
                                    ui.label(RichText::new("已解锁 ✔").color(p.success));
                                } else {
                                    ui.label(format!("{} %", a.percent));
                                }
                            },
                        );
                        w::progress(ui, p, f32::from(a.percent) / 100.0, 170.0);
                    });
                },
            );
        });
    }
}

pub fn console(ui: &mut Ui, app: &mut App, p: &Palette) {
    ui.heading("控制台");
    // Windows keeps the log in the Larp folder; on Linux it is where the start script puts it.
    let log = match app.os {
        crate::core::Os::Windows => "Larp 文件夹中的 logs\\play.log".to_owned(),
        crate::core::Os::Linux => app.places().play_log.display().to_string(),
    };
    w::muted(
        ui,
        p,
        format!(
            "游戏运行时 LARP 的启动器输出的内容，以及本启动器自己的消息。完整日志位于 {log}。"
        ),
    );
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        if ui
            .button("收集日志用于问题反馈")
            .on_hover_text(
                "将 play.log、崩溃列表、设置和系统信息打包为 zip，并替换其中的个人路径",
            )
            .clicked()
        {
            app.collect_logs();
        }
        if ui.button("打开日志文件夹").clicked() {
            app.run_action(Action::OpenLogs);
        }
        if ui.button("全部复制").clicked() {
            ui.ctx().copy_text(app.console.snapshot().join("\n"));
        }
        if w::text_button(ui, "清空").clicked() {
            app.console.clear();
        }
        ui.add_space(8.0);
        let name = "包含最新的崩溃转储";
        if w::toggle(ui, p, &mut app.cfg.include_dumps_in_reports, name, name)
            .on_hover_text("文件较大，包含崩溃时游戏的内存内容")
            .changed()
        {
            app.save_cfg();
        }
    });
    ui.add_space(8.0);
    let line_count = app.console.len();
    egui::Frame::new()
        .fill(ui.visuals().extreme_bg_color)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            let row = ui.text_style_height(&egui::TextStyle::Monospace);
            // The log takes the room that is left in the window.
            let height = (ui.clip_rect().bottom() - ui.cursor().top() - 40.0).max(200.0);
            let lines_area = w::scroll()
                .id_salt("console-lines")
                .auto_shrink([false, false])
                .max_height(height)
                .stick_to_bottom(true)
                .show_rows(ui, row, line_count.max(1), |ui, range| {
                    if line_count == 0 {
                        ui.monospace("（暂无内容）");
                        return;
                    }
                    // Release the console mutex before creating egui widgets.
                    for line in app.console.snapshot_range(range) {
                        ui.add(egui::Label::new(RichText::new(line).monospace()).selectable(true));
                    }
                });
            w::scroll_bar(ui, p, &lines_area, "日志滚动条");
        });
}

pub fn versions(ui: &mut Ui, app: &mut App, p: &Palette) {
    ui.heading("版本");
    ui.add_space(8.0);
    w::card(ui, p, |ui| {
        ui.set_width(ui.available_width());
        ui.label(format!("显卡：{}", app.gpu.summary()));
        ui.horizontal(|ui| {
            let l = ui.label("适用构建");
            let shown = if app.cfg.gpu_override.is_empty() {
                format!("自动检测（{}）", app.vendor().label())
            } else {
                app.vendor().label().to_owned()
            };
            egui::ComboBox::from_id_salt("gpu-override")
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for (value, text) in [
                        ("", "自动检测"),
                        ("nvidia", "NVIDIA"),
                        ("amd", "AMD"),
                        ("arc", "Intel Arc"),
                    ] {
                        if ui
                            .selectable_label(app.cfg.gpu_override == value, text)
                            .clicked()
                        {
                            app.cfg.gpu_override = value.to_owned();
                            app.save_cfg();
                        }
                    }
                })
                .response
                .labelled_by(l.id);
        });
        let installed = app.larp_version();
        ui.label(match &installed {
            Some(v) => format!("已安装：{v}，位置 {}", app.larp_root().display()),
            None => format!(
                "未安装。下载位置：{}",
                app.larp_root().display()
            ),
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("⟳ 检查新版本").clicked() {
                app.refresh_releases(true);
            }
            if let Some(prev) = install::rollback_target(&app.larp_root()) {
                if ui
                    .button(format!("回退到 {prev}"))
                    .on_hover_text(
                        "还原上次更新替换的程序文件。存档、缓存和设置不受影响。",
                    )
                    .clicked()
                {
                    app.confirm = Some(Confirm::Rollback);
                }
            }
            if ui.button("使用现有的 Larp 文件夹…").clicked() {
                app.pick_folder(Pick::LarpRoot);
            }
        });
        if !app.releases_note.is_empty() {
            w::muted(ui, p, app.releases_note.clone());
        }
    });
    let offered = app.offered();
    if offered.is_empty() {
        w::muted(
            ui,
            p,
            if app.releases.is_some() {
                "没有适用于本机的版本构建。请检查上方的“适用构建”。"
            } else {
                "点击“检查新版本”以加载列表。"
            },
        );
    }
    let installed = app.larp_version();
    let busy = app.task.is_some() || app.running.is_some();
    for (row, release) in offered.iter().take(15).enumerate() {
        w::card(ui, p, |ui| {
            ui.horizontal(|ui| {
                ui.label(theme::strong(&release.name).size(16.0));
                if release.prerelease {
                    ui.label(RichText::new("[预发布]").color(p.text_muted));
                }
                if installed.as_deref() == Some(release.tag.as_str()) {
                    ui.label(RichText::new("[已安装] ✔").color(p.success));
                }
                w::muted(ui, p, release.published.get(..10).unwrap_or("").to_owned());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !release.page_url.is_empty()
                        && w::text_button(ui, "更新说明 ↗")
                            .on_hover_text(format!("{} 的发布说明", release.tag))
                            .clicked()
                    {
                        app.open_url(&release.page_url);
                    }
                    for flavor in app.flavors().into_iter().rev() {
                        let Some(full) = release.asset(flavor, AssetKind::Full) else {
                            continue;
                        };
                        let is_installed = installed.as_deref() == Some(release.tag.as_str());
                        let verb = if is_installed {
                            "修复"
                        } else if installed.is_some() {
                            "切换到"
                        } else {
                            "安装"
                        };
                        let text = format!(
                            "{verb} {}（{}，{}）",
                            release.tag,
                            flavor.label(),
                            timefmt::size(full.size)
                        );
                        // With nothing installed, the newest version is the thing to press.
                        let clicked = ui
                            .add_enabled_ui(!busy, |ui| {
                                if row == 0 && installed.is_none() {
                                    w::primary(ui, p, &text).clicked()
                                } else {
                                    ui.button(text).clicked()
                                }
                            })
                            .inner;
                        if clicked {
                            app.install(release.clone(), flavor, is_installed);
                        }
                    }
                });
            });
        });
    }
}

pub fn about(ui: &mut Ui, app: &mut App, art: &Art, p: &Palette) {
    ui.horizontal(|ui| {
        ui.add(
            egui::Image::new(&art.badge)
                .fit_to_exact_size(Vec2::splat(80.0))
                .alt_text("LarpCity 徽标"),
        );
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.heading(crate::APP_NAME);
            ui.label(format!("版本 {}", crate::APP_VERSION));
            w::muted(
                ui,
                p,
                "安装、更新并启动 LARP。无遥测、无后台服务、无需账号。",
            );
        });
    });
    if let Some(u) = app.update.clone() {
        w::card(ui, p, |ui| {
            ui.label(theme::strong(format!(
                "提示：启动器 {} 已发布。",
                u.version
            )));
            if !u.notes.is_empty() {
                w::muted(ui, p, u.notes.clone());
            }
            if let Some(url) = &u.page_url {
                if ui.button("打开发布页面 ↗").clicked() {
                    app.open_url(url);
                }
            }
        });
    }
    w::heading(ui, p, "相关链接");
    ui.horizontal_wrapped(|ui| {
        if ui.button("☕ 在 Ko-fi 上支持作者").clicked() {
            app.open_url(crate::KOFI_URL);
        }
        if ui.button("🌐 网站").clicked() {
            app.open_url(crate::WEBSITE_URL);
        }
        if !app.cfg.update_url.trim().is_empty()
            && ui.button("检查启动器更新").clicked()
        {
            app.check_update();
        }
    });
    w::muted(
        ui,
        p,
        format!("{}   ·   {}", crate::KOFI_URL, crate::WEBSITE_URL),
    );
    w::heading(ui, p, "致谢");
    ui.label("后端设计（显卡与系统检测、版本选择、安装与启动约定）：Hi_Voltag3 的 larp-launcher，github.com/C650Server/larpcity-launcher。");
    ui.label("界面设计、棕榈叶徽标和 larpcity 字标：owsware。");
    ui.label("LARP 本体：LarpCity 贡献者。");
    ui.label("字体：Inter（The Inter Project Authors）；中文回退字体 Noto Sans SC（Google / Adobe）。二者均以 SIL Open Font License 1.1 授权。");
    w::heading(ui, p, "许可协议");
    ui.label("GPL-3.0-or-later。此处显示的游戏名称、图标和图片读取自你自己的游戏文件夹，不属于本程序。");
    w::heading(ui, p, "本机");
    w::muted(
        ui,
        p,
        format!(
            "{} · {} · {} MB · {}",
            app.sys.os,
            app.sys.cpu,
            app.sys.ram_mb,
            app.gpu.summary()
        ),
    );
}
