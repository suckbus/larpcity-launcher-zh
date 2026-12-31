// SPDX-License-Identifier: GPL-3.0-or-later
//! What Settings knows of the disk space LARP takes, and the clearing of what is left
//! over. The work itself is in `core::disk`, on a thread of its own.

use super::{App, Msg, NoticeKind, Page, Task};
use crate::core::disk::{self, Folders, Leftovers, Usage};
use crate::core::driverstore::{Driver, Emptied, Store, Stores};
use crate::core::{Os, carry, download, gpu, timefmt};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

pub enum Done {
    /// The count that was asked for with this number.
    Counted(u64, Usage),
    Cleared(Result<Option<u64>, String>),
    StoreEmptied(Emptied),
}

#[derive(Default)]
pub struct State {
    /// The last count; while it is counted again the numbers from before stay.
    pub usage: Option<Usage>,
    /// The count under way, by its number.
    counting: Option<u64>,
    asked: u64,
    /// `usage` is of these folders, as they are now.
    fresh: bool,
}

impl State {
    pub fn counting(&self) -> bool {
        self.counting.is_some()
    }
    /// The folders have changed: they are counted again when Settings is there.
    pub(super) fn forget(&mut self) {
        self.fresh = false;
        self.counting = None;
    }
}

const GAME_RUNS: &str = "游戏正在运行。请先关闭游戏再清理着色器。";

impl App {
    fn grown_folders(&self) -> Folders {
        // Only the folders on Windows name a driver. Never the graphics card of the person
        // at the keyboard for a made-up player.
        let cards = if self.os == Os::Windows && self.user.is_real() {
            gpu::detect_now()
        } else {
            self.gpu.clone()
        };
        let drivers = cards.adapters.into_iter().map(|a| a.driver).collect();
        let places = self.places();
        let stores = Stores::of(&self.user, self.os, &places.cache);
        Folders::of(&places, self.cache_now(), &self.dirs, self.os, drivers, stores)
    }

    /// Counts once Settings is open, and never beside the game or another job: that would
    /// only make the drive slower for them. Called with every frame.
    pub(super) fn look_at_disk(&mut self) {
        if self.page == Page::Settings
            && !self.disk.fresh
            && !self.disk.counting()
            && self.task.is_none()
            && self.running.is_none()
        {
            self.count_disk();
        }
    }

    pub fn count_disk(&mut self) {
        self.disk.asked += 1;
        let number = self.disk.asked;
        self.disk.counting = Some(number);
        let folders = self.grown_folders();
        let (tx, wake) = (self.tx.clone(), self.wake.clone());
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Disk(Done::Counted(number, folders.count())));
            wake();
        });
    }

    /// Why nothing can be cleared now, if so.
    pub fn cannot_clear(&self) -> Option<&'static str> {
        if self.running.is_some() {
            Some(GAME_RUNS)
        } else if self.task.is_some() || self.carry.busy {
            Some("请等待当前任务完成。")
        } else {
            None
        }
    }

    pub(super) fn clear_leftovers(&mut self, approved: Leftovers) {
        self.clear("正在清理旧的着色器", move |folders, free, progress, cancel| {
            Done::Cleared(disk::clear(folders, &approved, free, progress, cancel))
        });
    }

    pub(super) fn empty_driver_stores(&mut self, confirmed: Vec<Store>) {
        let processes = self.processes.clone();
        self.clear("正在清空显卡驱动的着色器存储", move |folders, free, progress, cancel| {
            // The driver's store is that of any LARP on this PC, also of one the launcher does
            // not know.
            let free = || {
                free()?;
                match carry::any_game_runs(&processes) {
                    Ok(false) => Ok(()),
                    Ok(true) => Err(GAME_RUNS.to_owned()),
                    Err(e) => Err(format!("Windows 未说明游戏是否正在运行，因此不再继续删除：{e}。")),
                }
            };
            Done::StoreEmptied(folders.stores.empty(&confirmed, &free, progress, cancel))
        });
    }

    /// Runs `work` as the current job, unless the game or another job runs.
    fn clear(
        &mut self,
        label: &str,
        work: impl FnOnce(&Folders, &dyn Fn() -> Result<(), String>, &dyn Fn(u64, u64), &AtomicBool) -> Done
        + Send
        + 'static,
    ) {
        // The cache can be shared with a Larp folder used before.
        let programs: Vec<PathBuf> = std::iter::once(self.larp_root())
            .chain(self.cfg.earlier_roots.iter().map(PathBuf::from))
            .map(|root| root.join("bin").join("larp.exe"))
            .collect();
        let why = self
            .cannot_clear()
            .or_else(|| carry::game_runs(&programs, &self.processes).then_some(GAME_RUNS));
        if let Some(why) = why {
            self.notify(NoticeKind::Error, why);
            return;
        }
        let task = Task {
            label: label.into(),
            done: Default::default(),
            total: Arc::new(AtomicU64::new(0)),
            cancel: Default::default(),
        };
        let (done, total, cancel) = (task.done.clone(), task.total.clone(), task.cancel.clone());
        let (tx, wake) = (self.tx.clone(), self.wake.clone());
        self.task = Some(task);
        let (folders, processes) = (self.grown_folders(), self.processes.clone());
        std::thread::spawn(move || {
            let progress = |d: u64, t: u64| {
                done.store(d, Ordering::Relaxed);
                total.store(t, Ordering::Relaxed);
                wake();
            };
            let free = || match carry::game_runs(&programs, &processes) {
                true => Err(GAME_RUNS.to_owned()),
                false => Ok(()),
            };
            let _ = tx.send(Msg::Disk(work(&folders, &free, &progress, &cancel)));
            wake();
        });
    }

    pub(super) fn disk_done(&mut self, done: Done) {
        match done {
            // One asked for before the folders changed says nothing about them now.
            Done::Counted(number, usage) if self.disk.counting == Some(number) => {
                self.disk.counting = None;
                self.disk.fresh = true;
                self.disk.usage = Some(usage);
            }
            Done::Counted(..) => {}
            Done::Cleared(result) => {
                self.task = None;
                self.disk.forget();
                match result {
                    Ok(None) => self.count_disk(),
                    Ok(Some(bytes)) => self.notify(
                        NoticeKind::Success,
                        format!("已清理 {} 的旧着色器。", timefmt::size(bytes)),
                    ),
                    Err(e) if e == download::CANCELLED => self.notify(
                        NoticeKind::Info,
                        "已停止。剩余内容可稍后清理。",
                    ),
                    Err(e) => self.notify(NoticeKind::Error, e),
                }
            }
            Done::StoreEmptied(result) => {
                self.task = None;
                self.disk.forget();
                let (kind, text) = store_emptied(&result);
                self.notify(kind, text);
            }
        }
    }
}

/// What is said once the driver's store was emptied.
fn store_emptied(done: &Emptied) -> (NoticeKind, String) {
    let files = |n: usize, one: &str, more: &str| if n == 1 { format!("1 个文件{one}") } else { format!("{n} 个文件{more}") };
    let stopped = done.ended.as_deref() == Some(download::CANCELLED);
    let mut said = Vec::new();
    match &done.ended {
        Some(_) if stopped => said.push("已停止。".to_owned()),
        Some(why) => said.push(why.clone()),
        None => {}
    }
    if done.deleted > 0 {
        said.push(format!("已删除 {} 的显卡驱动着色器。", timefmt::size(done.bytes)));
    } else if done.uncertain == 0 {
        said.push("未删除任何内容。".to_owned());
    }
    if done.uncertain > 0 {
        said.push(files(
            done.uncertain,
            "可能已删除或仍然存在：Windows 未能确认。",
            "可能已删除或仍然存在：Windows 未能确认。",
        ));
    }
    for folder in &done.unread {
        let what = if folder.driver == Driver::Amd { "其中的 AMD 文件全部保留" } else { "其中可能还留有其他文件" };
        said.push(format!("{} 未能完整读取，因此{what}。", folder.dir.display()));
    }
    if done.kept > 0 && done.ended.is_some() {
        // Some of them can have been free to go.
        said.push(files(done.kept, "仍保留。", "仍保留。"));
    } else if done.kept > 0 {
        said.push(files(
            done.kept,
            "仍保留：另一个程序正在占用它，或 Windows 不允许删除。",
            "仍保留：其他程序正在占用它们，或 Windows 不允许删除。",
        ));
        if done.deleted == 0 {
            said.push("请关闭游戏和浏览器，或在重启电脑后立即重试。".to_owned());
        }
    }
    if stopped {
        said.push("仍然存在的内容可以稍后再删除。".to_owned());
    }
    let kind = if done.uncertain > 0 || (done.ended.is_some() && !stopped) {
        NoticeKind::Error
    } else if stopped || done.deleted == 0 || !done.unread.is_empty() {
        NoticeKind::Info
    } else {
        NoticeKind::Success
    };
    (kind, said.join(" "))
}

/// What the dialog says before the driver's store is emptied.
pub fn store_question(stores: &[Store]) -> String {
    let folders: Vec<String> = stores
        .iter()
        .map(|s| format!("{}（位于 {}）", timefmt::size(s.bytes), s.dir.display()))
        .collect();
    let others = stores.iter().any(|s| s.driver == Driver::Nvidia { only_ours: false });
    format!(
        "显卡驱动会在 LARP 之外保存自己编译的着色器。将删除：{}。\n驱动在需要时会重新生成它们，因此下次启动{}耗时更长，且开始时可能卡顿。当该存储变得非常大或包含损坏内容时，这会有帮助；经常清空只会浪费时间。LARP 自己的着色器缓存、存档和设置会保留。",
        folders.join(", "),
        if others { " LARP 及所有其他游戏时" } else { "" },
    )
}

/// What the dialog says before anything is deleted.
pub fn question(found: &Leftovers) -> String {
    format!(
        "{}（{}）中的以下内容将被删除：已不再安装的显卡驱动所编译的着色器，以及当前版本不读取的旧版 LARP 着色器。存档、设置和正在使用的着色器会保留。\n如果回退到旧驱动或旧版本，其下次启动会更慢，因为需要重新编译着色器。",
        timefmt::size(found.bytes),
        if found.folders == 1 { "一个文件夹".to_owned() } else { format!("{} 个文件夹", found.folders) },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{net::Net, ziputil::temp_dir};
    use crate::ui::app::Confirm;
    use std::{fs, time::Duration};

    fn stale_confirmation(change_root: bool) {
        let demo = crate::demo::build(&temp_dir("disk-confirm"));
        let card = gpu::Adapter {
            name: "card".into(),
            vendor: gpu::Vendor::Nvidia,
            vram: 8 << 30,
            driver: "32.0.15.7270".into(),
        };
        let mut app = App::new(demo.dirs.clone(), Net::new(true), gpu::GpuInfo::from_adapters(vec![card]));
        app.os = Os::Windows;
        let seed = |cache: PathBuf, old: &str| {
            let p = cache.join("pipelines");
            let current = format!("blobs-windows-v1-{}-00200000000f1c66-plain", "ab".repeat(32));
            fs::create_dir_all(p.join(current)).unwrap();
            fs::create_dir_all(p.join(old)).unwrap();
            let entry = p.join(old).join("entry");
            fs::write(&entry, "old").unwrap();
            entry
        };
        let cache = app.places().cache;
        let first = seed(cache.clone(), "blobs");
        let found = app.grown_folders().count().leftovers;
        assert_eq!((found.folders, found.bytes), (1, 3));
        let other = if change_root {
            fs::write(app.places().env_file, "LARP_CACHE_DIR=another").unwrap();
            assert_ne!(app.places().cache, cache);
            seed(app.places().cache, "blobs")
        } else {
            fs::rename(first.parent().unwrap(), cache.join("pipelines/blobs-pix")).unwrap();
            cache.join("pipelines/blobs-pix/entry")
        };
        app.confirmed(Confirm::ClearLeftovers(found));
        assert!(app.task.is_some());
        while app.task.is_some() || app.disk.counting() {
            if let Msg::Disk(done) = app.rx.recv_timeout(Duration::from_secs(10)).unwrap() {
                app.disk_done(done);
            }
        }
        assert!(other.is_file(), "the replacement was never approved");
        assert_eq!(app.disk.usage, Some(app.grown_folders().count()));
        fs::remove_dir_all(demo.home).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn the_drivers_store_is_emptied_once_confirmed_and_counted_again() {
        let demo = crate::demo::build(&temp_dir("disk-driver-store"));
        let mut app = App::new(demo.dirs.clone(), Net::new(true), gpu::GpuInfo::default());
        app.os = Os::Windows;
        app.user = crate::core::userenv::UserEnv::sandbox(&demo.home);
        let store = demo.home.join("AppData/Local/NVIDIA/DXCache");
        fs::create_dir_all(&store).unwrap();
        fs::write(store.join("0002a9db001caae5.nvph"), "shader").unwrap();
        let found = app.grown_folders().count().stores;
        assert_eq!(found.iter().map(|s| s.bytes).collect::<Vec<_>>(), [6]);
        app.confirmed(Confirm::EmptyDriverStores(found));
        assert!(app.task.is_some());
        while app.task.is_some() {
            if let Msg::Disk(done) = app.rx.recv_timeout(Duration::from_secs(10)).unwrap() {
                app.disk_done(done);
            }
        }
        assert_eq!(app.grown_folders().count().stores, []);
        assert!(!app.disk.fresh, "Settings counts again");
        fs::remove_dir_all(demo.home).unwrap();
    }

    #[test]
    fn what_was_deleted_and_what_stays_is_said() {
        let went = Emptied { bytes: 6 << 30, deleted: 2, ..Default::default() };
        let said = |done: Emptied| {
            let (kind, text) = store_emptied(&done);
            (kind, text.replace("6.0 GB of the graphics driver's shaders were deleted.", "WENT"))
        };
        let holds = |done: Emptied, kind: NoticeKind, words: &[&str], never: &str| {
            let (is, text) = said(done);
            assert_eq!(is, kind, "{text}");
            assert!(words.iter().all(|word| text.contains(word)) && !text.contains(never), "{text}");
        };
        assert_eq!(said(went.clone()), (NoticeKind::Success, "WENT".to_owned()));
        holds(Emptied { kept: 1, ..went.clone() }, NoticeKind::Success, &["WENT One file stays: "], "restart");
        holds(Emptied { kept: 4, ..Default::default() }, NoticeKind::Info, &["Nothing was deleted. 4 files stay: ", "restart"], "WENT");
        // Neither deleted nor kept, and nothing says that all stayed.
        let uncertain = Emptied { uncertain: 1, ..Default::default() };
        holds(uncertain, NoticeKind::Error, &["One file may be deleted or still there"], "Nothing was deleted");
        for (driver, words) in [(Driver::Amd, "其中的 AMD 文件全部保留"), (Driver::Nvidia { only_ours: false }, "more files can be left")] {
            let unread = vec![crate::core::driverstore::Unread { driver, dir: "C:/driver".into(), stay: 0 }];
            holds(Emptied { unread, ..went.clone() }, NoticeKind::Info, &["WENT C:/driver could not be read whole", words], "stays");
        }
        // What went before a stop or a started game is said, too.
        let ended = |why: &str| Emptied { ended: Some(why.to_owned()), ..went.clone() };
        holds(ended(download::CANCELLED), NoticeKind::Info, &["Stopped. WENT", "later"], "Cancelled");
        holds(ended(GAME_RUNS), NoticeKind::Error, &[GAME_RUNS, "WENT"], "Stopped");
        holds(Emptied { kept: 1, ..ended(GAME_RUNS) }, NoticeKind::Error, &["WENT One file stays."], "another program");
    }

    #[test]
    fn a_different_cache_needs_confirmation_even_at_the_same_size() {
        stale_confirmation(true);
    }

    #[test]
    fn different_leftovers_need_confirmation_even_at_the_same_size() {
        stale_confirmation(false);
    }
}
