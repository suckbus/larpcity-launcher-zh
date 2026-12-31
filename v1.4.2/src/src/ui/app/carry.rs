// SPDX-License-Identifier: GPL-3.0-or-later
//! What the screens can ask about the cache of an older version: look for one, say
//! what bringing it along means, and do it. The work itself is in `core::carry`.

use super::{App, Confirm, Msg, NoticeKind, Task};
use crate::core::carry::{self, CacheAt, Found, Plan};
use crate::core::config::Config;
use crate::core::{download, install, larp, timefmt};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// How many Larp folders used before are remembered.
const REMEMBERED: usize = 5;

pub enum Done {
    /// The look around for the Larp folder named is finished.
    Looked(PathBuf, Option<Found>),
    Measured(Result<Plan, String>),
    Copied(Box<Plan>, Result<(), String>),
}

#[derive(Default)]
pub struct State {
    /// The older cache that Home offers.
    pub offer: Option<Found>,
    /// Folders are being looked through or counted.
    pub busy: bool,
    /// The folder typed in Settings.
    pub input: String,
    /// The Larp folder that was looked around for.
    looked: Option<PathBuf>,
}

impl App {
    pub(super) fn cache_now(&self) -> CacheAt {
        CacheAt::of(
            &self.larp_root(),
            self.os,
            &self.user,
            self.profile().as_deref(),
        )
    }

    /// Looks for an older cache once for each Larp folder, in the background. Called
    /// with every frame.
    pub(super) fn look_for_old_cache(&mut self) {
        if !self.cfg.onboarded || self.carry.busy || self.task.is_some() || self.running.is_some() {
            return;
        }
        let root = self.larp_root();
        if self.carry.looked.as_ref() == Some(&root) {
            return;
        }
        self.carry.looked = Some(root.clone());
        self.carry.offer = None;
        if !self.larp_installed() {
            return;
        }
        if Path::new(&self.cfg.cache_offer_declined) == root {
            // No offer here, but a copy started from Settings can have been cut short.
            let (os, user, profile) = (self.os, self.user.clone(), self.profile());
            self.in_background(move || {
                carry::tidy(&root, os, &user, profile.as_deref());
                Done::Looked(root, None)
            });
            return;
        }
        let mut known: Vec<PathBuf> = self.cfg.earlier_roots.iter().map(PathBuf::from).collect();
        known.push(self.dirs.default_larp_root());
        known.extend(
            std::env::current_exe()
                .ok()
                .and_then(|exe| install::bundled_root(&exe, self.os)),
        );
        let (os, user, profile) = (self.os, self.user.clone(), self.profile());
        self.in_background(move || {
            let found = carry::look_around(&root, &known, os, &user, profile.as_deref());
            Done::Looked(root, found)
        });
    }

    /// Lets the next frame look again: folders or files changed.
    pub(super) fn look_for_old_cache_again(&mut self) {
        self.carry.looked = None;
    }

    fn in_background(&mut self, work: impl FnOnce() -> Done + Send + 'static) {
        let (tx, wake) = (self.tx.clone(), self.wake.clone());
        self.carry.busy = true;
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Carry(work()));
            wake();
        });
    }

    /// Notes the Larp folder used until now in `cfg`: its cache may be wanted later.
    pub(super) fn remember_root(&self, next: &Path, cfg: &mut Config) {
        let old = self.larp_root();
        if old == next || !larp::is_root(&old, self.os) {
            return;
        }
        let old = old.to_string_lossy().into_owned();
        cfg.earlier_roots.retain(|r| *r != old);
        cfg.earlier_roots.insert(0, old);
        cfg.earlier_roots.truncate(REMEMBERED);
    }

    /// Why the cache cannot be changed now, if it cannot.
    fn cache_in_use(&self, programs: &[PathBuf]) -> Option<&'static str> {
        if self.running.is_some() || carry::game_runs(programs, &self.processes) {
            Some(GAME_RUNS)
        } else if self.task.is_some() {
            Some("请等待当前任务完成。")
        } else if self.carry.busy {
            Some("启动器仍在查找文件夹。请稍后重试。")
        } else {
            None
        }
    }

    /// A folder the player chose.
    pub fn look_for_cache_in(&mut self, dir: &str) {
        let dir = Path::new(dir.trim().trim_matches('"'));
        match carry::look_in(dir, self.os, &self.user, self.profile().as_deref()) {
            Ok(found) => self.measure_cache(found),
            Err(e) => self.notify(NoticeKind::Error, e),
        }
    }

    /// Counts what would be copied, then asks. Nothing is copied before the answer.
    pub fn measure_cache(&mut self, found: Found) {
        if !self.larp_installed() {
            self.notify(NoticeKind::Error, "请先安装 LARP。");
            return;
        }
        if let Some(why) = self.cache_in_use(&[]) {
            self.notify(NoticeKind::Error, why);
            return;
        }
        let to = self.cache_now();
        self.in_background(move || Done::Measured(carry::measure(found, to, &carry::drive)));
    }

    /// No to the offer on Home, for this Larp folder.
    pub fn decline_cache(&mut self) {
        self.cfg.cache_offer_declined = self.larp_root().to_string_lossy().into_owned();
        self.carry.offer = None;
        self.save_cfg();
    }

    pub(super) fn carry_cache(&mut self, plan: Plan) {
        let programs = plan.programs(&self.larp_root());
        let processes = self.processes.clone();
        if let Some(why) = self.cache_in_use(&programs) {
            self.notify(NoticeKind::Error, why);
            return;
        }
        let task = Task {
            label: "正在复制着色器缓存".into(),
            done: Default::default(),
            total: Arc::new(AtomicU64::new(plan.bytes)),
            cancel: Default::default(),
        };
        let (done, total, cancel) = (task.done.clone(), task.total.clone(), task.cancel.clone());
        let (tx, wake) = (self.tx.clone(), self.wake.clone());
        self.task = Some(task);
        std::thread::spawn(move || {
            let progress = |d: u64, t: u64| {
                done.store(d, Ordering::Relaxed);
                total.store(t, Ordering::Relaxed);
                wake();
            };
            let clear = || match carry::game_runs(&programs, &processes) {
                true => Err(GAME_RUNS.to_owned()),
                false => Ok(()),
            };
            let result = carry::copy(&plan, &carry::drive, &clear, &progress, &cancel);
            let _ = tx.send(Msg::Carry(Done::Copied(Box::new(plan), result)));
            wake();
        });
    }

    pub(super) fn carry_done(&mut self, done: Done) {
        match done {
            Done::Looked(root, found) => {
                self.carry.busy = false;
                if root == self.larp_root() {
                    self.carry.offer = found;
                }
            }
            Done::Measured(result) => {
                self.carry.busy = false;
                match result {
                    Ok(plan) if plan.is_empty() => self.notify(
                        NoticeKind::Info,
                        "该缓存中的内容这里都已存在，没有需要复制的。",
                    ),
                    Ok(plan) => self.confirm = Some(Confirm::CarryCache(plan)),
                    Err(e) => self.notify(NoticeKind::Error, e),
                }
            }
            Done::Copied(plan, result) => {
                self.task = None;
                self.disk.forget();
                match result {
                    Ok(()) => {
                        self.carry.offer = None;
                        self.notify(
                            NoticeKind::Success,
                            format!(
                                "着色器缓存已复制（{} 个文件，{}）。下次启动只会编译此版本改动的部分。旧文件夹未被修改。",
                                plan.files,
                                timefmt::size(plan.bytes)
                            ),
                        );
                    }
                    Err(e) if e == download::CANCELLED => self.notify(
                        NoticeKind::Info,
                        "已取消。已复制的部分会被删除，旧文件夹未被修改。",
                    ),
                    Err(e) => self.notify(NoticeKind::Error, e),
                }
            }
        }
    }
}

const GAME_RUNS: &str = "游戏正在运行。请先关闭游戏，再复制着色器缓存。";

/// What the dialog says before anything is copied.
pub fn question(plan: &Plan) -> String {
    let free = plan.free.map_or(String::new(), |free| {
        format!("，其中可用 {}", timefmt::size(free))
    });
    let to = plan.to.shaders.parent().unwrap_or(&plan.to.shaders);
    let drawn = match plan.pipelines {
        0 => String::new(),
        n => format!(" 它还记录了游戏绘制过的另外 {n} 条管线，会在启动时预先准备，而不是游玩过程中准备。"),
    };
    format!(
        "找到：{}。\n将把 {} 个文件（{}）复制到 {}{free}。{drawn}\n旧文件夹只会被读取，缓存保留原样。当前缓存已有的内容保持不变。存档与设置不会复制。此过程可能需要几分钟，完成前无法从这里启动游戏，你可以取消。",
        plan.found.name(),
        plan.files,
        timefmt::size(plan.bytes),
        to.display(),
    )
}
