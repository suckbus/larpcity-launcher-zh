// SPDX-License-Identifier: GPL-3.0-or-later
//! "Check game files": what the screens can ask. The check itself is in the
//! `larp-archives` crate, which `larp check-files` uses too.

use super::{App, Msg, NoticeKind, Task};
use larp_archives::{Mode, Report, Stopped};
use std::path::PathBuf;
use std::sync::atomic::Ordering;

/// The last check of this run of the launcher.
pub struct Checked {
    pub folder: PathBuf,
    pub report: Report,
}

pub struct Done {
    folder: PathBuf,
    result: Result<Report, Stopped>,
}

impl App {
    /// Checks the game folder in the background. It is only read.
    pub fn check_files(&mut self, mode: Mode) {
        let why_not = if self.running.is_some() {
            Some("请先关闭游戏，再检查游戏文件。")
        } else if self.task.is_some() {
            Some("请等待当前任务完成。")
        } else {
            None
        };
        if let Some(why) = why_not {
            self.notify(NoticeKind::Error, why);
            return;
        }
        let Some(folder) = self.game.as_ref().map(|g| g.dir.clone()) else {
            self.notify(NoticeKind::Error, "请先选择游戏文件夹。");
            return;
        };
        let task = Task {
            label: "正在检查游戏文件".into(),
            done: Default::default(),
            total: Default::default(),
            cancel: Default::default(),
        };
        let (done, total, cancel) = (task.done.clone(), task.total.clone(), task.cancel.clone());
        let (tx, wake) = (self.tx.clone(), self.wake.clone());
        self.checked = None;
        self.task = Some(task);
        std::thread::spawn(move || {
            let progress = |d: u64, t: u64| {
                done.store(d, Ordering::Relaxed);
                total.store(t, Ordering::Relaxed);
                wake();
            };
            let result = larp_archives::check_folder(&folder, mode, &progress, &cancel);
            let _ = tx.send(Msg::Files(Done { folder, result }));
            wake();
        });
    }

    pub(super) fn files_checked(&mut self, done: Done) {
        self.task = None;
        match done.result {
            Ok(report) => {
                let all = report.files.len();
                match report.problems().count() {
                    0 => self.notify(
                        NoticeKind::Success,
                        format!("已检查 {all} 个游戏文件，未发现损坏。"),
                    ),
                    n => self.notify(
                        NoticeKind::Error,
                        format!(
                            "{all} 个游戏文件中有 {n} 个存在问题；设置页面的 {} 会列出它们并说明处理方法。",
                            super::FOLDERS_SECTION
                        ),
                    ),
                }
                self.checked = Some(Checked {
                    folder: done.folder,
                    report,
                });
            }
            Err(Stopped::Cancelled) => self.notify(NoticeKind::Info, "检查已取消。"),
            Err(Stopped::NotAGameFolder(why)) => self.notify(NoticeKind::Error, why),
        }
    }
}
