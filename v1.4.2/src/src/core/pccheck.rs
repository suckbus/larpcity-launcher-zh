// SPDX-License-Identifier: GPL-3.0-or-later
//! What on this PC can make the game crash or stutter, in plain words, and what the
//! player can do about it. The page that names such things to the player was the idea of
//! the Coroq contributors; the checks and the code are LARP's own.
//!
//! [`checks`] is made from what was read ([`Reading`]) and from what the launcher knows
//! anyway, so every answer can be tested without the PC it is about. Something that could
//! not be read is said to be not known, and never held against the PC.

mod read;
#[cfg(test)]
mod tests;

pub use read::{read, read_dangers};

use super::Os;
use super::config::ConsoleProfile;
use super::gpu::{GpuInfo, Vendor};
use super::links::WindowsPage;
use super::shaderheap::CacheLimit;
use super::sysinfo::SystemInfo;
use super::{recommend, timefmt};
use larp_pccheck::{
    Drive, DriveKind, PageFile, RUN_COMMIT_LEAST_MIB, RUN_COMMIT_MIB, RamSpeed, SystemCommit,
    commit_room_mib, page_file_advice,
};

/// How a check came out, the worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    /// It can end the game, or its saves: asked about before Play.
    Danger,
    /// It can make the game crash or stutter on some PCs.
    Look,
    /// Not known: no sign of a problem.
    Unknown,
    Fine,
}

/// What the button beside an advice does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Help {
    /// Opens a page of Windows' own settings, where the player changes it.
    Windows(WindowsPage),
    /// The driver page of the card's maker.
    Driver(&'static str),
    /// The row with the command, in the launcher's settings.
    ShaderHeap,
    /// The review of the recommended settings.
    Recommended,
}

/// One thing looked at, in words for the player. No path is ever in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// Its fixed name, for remembering what the player has seen.
    pub id: String,
    pub state: State,
    pub name: &'static str,
    /// What was found.
    pub value: String,
    /// What it does and what to do about it; empty unless it is a [`State::Danger`] or
    /// [`State::Look`].
    pub advice: String,
    pub help: Option<Help>,
    /// Home says this in a line of its own.
    pub on_home: bool,
}

/// What a folder on a drive is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Game,
    Larp,
    Cache,
    Saves,
}

impl Role {
    fn label(self) -> &'static str {
        match self {
            Role::Game => "游戏",
            Role::Larp => "LARP",
            Role::Cache => "缓存",
            Role::Saves => "存档",
        }
    }
}

/// What was asked of the system. Everything left out is not known.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub commit: Option<SystemCommit>,
    pub page_files: Option<Vec<PageFile>>,
    /// Free bytes of the drives the page files are on, by letter.
    pub page_drives: Vec<(u8, u64)>,
    pub ram_speed: Option<RamSpeed>,
    /// The day the card's driver is from, in Unix seconds.
    pub driver_date: Option<u64>,
    /// Bytes of the card's memory that the processor reaches at once.
    pub card_window: Option<u64>,
    /// Windows' Developer Mode.
    pub developer_mode: Option<bool>,
    pub power_saver: Option<bool>,
    /// The drive each folder is on.
    pub drives: Vec<(Role, Drive)>,
}

impl Reading {
    /// The PC of `--demo` and of the pictures: one that has something worth a look.
    pub fn example() -> Self {
        const GB: u64 = 1 << 30;
        let drive = |letter: char, free, kind| Drive {
            id: letter.to_string(),
            letter: Some(letter as u8),
            free: Some(free * GB),
            kind: Some(kind),
        };
        let (games, system) = (drive('D', 212, DriveKind::HardDisk), drive('C', 86, DriveKind::Ssd));
        Reading {
            commit: Some(SystemCommit { used: 12 * GB, limit: 36 * GB }),
            page_files: Some(vec![PageFile { drive: Some(b'C'), size: 4 * GB, most: 32 * GB }]),
            page_drives: vec![(b'C', 86 * GB)],
            ram_speed: Some(RamSpeed::Below { configured: 2133, rated: 3200 }),
            driver_date: None,
            card_window: Some(8 * GB),
            developer_mode: Some(false),
            power_saver: Some(false),
            drives: vec![
                (Role::Game, games.clone()),
                (Role::Larp, games.clone()),
                (Role::Cache, games),
                (Role::Saves, system),
            ],
        }
    }

    fn page_drive_free(&self, letter: u8) -> Option<u64> {
        self.page_drives
            .iter()
            .find(|(l, _)| *l == letter)
            .map(|(_, free)| *free)
    }
}

/// NVIDIA's shader heap for larp.exe, as far as the launcher knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heap {
    /// Another maker's card, or another system.
    NotForThisCard,
    NotInstalled,
    Asking,
    Failed,
    /// Whether it is too small, and how it is set.
    Known { too_small: bool, line: String },
}

/// Everything the checks are made from.
pub struct Facts<'a> {
    pub os: Os,
    pub reading: &'a Reading,
    pub sys: &'a SystemInfo,
    pub gpu: &'a GpuInfo,
    pub console: ConsoleProfile,
    pub small_card_on: bool,
    pub heap: Heap,
    /// NVIDIA's limit for the shaders it keeps on the drive.
    pub shader_cache: Option<CacheLimit>,
    /// Unix seconds.
    pub now: u64,
}

const DAY: u64 = 86_400;
/// A driver older than this is worth a look.
const OLD_DRIVER_DAYS: u64 = 365;
/// Before this a card that can run LARP had no driver: such a date is a filler.
const FIRST_DRIVER: u64 = 1_514_764_800;
/// LARP's texture cache takes nothing more in while less than this is free on its drive
/// (`docs/faq.md`, question 12).
const CACHE_KEEPS_FREE: u64 = 10 << 30;
/// Less than this on the drive of the saves, and one more save may not fit.
const SAVES_NEED: u64 = 1 << 30;
/// NVIDIA's limit under which `larp.exe nv-profile` advises a larger one, in MiB.
const SHADER_CACHE_ENOUGH_MB: u32 = 10_240;
/// Windows 10 1909, the oldest that the DirectX parts beside larp.exe run on.
const OLDEST_WINDOWS: u32 = 18_363;

/// All checks there are for this system, the worst first.
pub fn checks(facts: &Facts) -> Vec<Check> {
    let mut all = Vec::new();
    if facts.os == Os::Windows {
        all.push(memory_left(facts.reading));
    }
    all.push(ram(facts.sys));
    all.push(card(facts));
    if facts.os == Os::Windows {
        all.push(ram_speed(facts.reading));
        all.push(driver(facts));
        all.extend(card_reach(facts));
        all.extend(shader_heap(&facts.heap));
        all.extend(shader_cache(facts));
        all.extend(drives(facts.reading));
        all.push(windows(facts.sys));
        all.push(power(facts.reading));
    }
    all.sort_by_key(|c| c.state);
    all
}

/// The checks that end in a question before Play, from a fresh reading of the memory
/// and of the drive with the saves.
pub fn dangers(reading: &Reading) -> Vec<Check> {
    let mut found = vec![memory_left(reading)];
    found.extend(drives(reading));
    found.retain(|c| c.state == State::Danger);
    found
}

/// One line for the whole page.
pub fn summary(checks: &[Check]) -> String {
    let count = |state| checks.iter().filter(|c| c.state == state).count();
    let things = |n: usize| match n {
        1 => "1 项".to_owned(),
        n => format!("{n} 项"),
    };
    match (count(State::Danger), count(State::Look)) {
        (0, 0) => "未发现会妨碍游戏运行的问题。".to_owned(),
        (0, look) => format!("有 {}值得留意。", things(look)),
        (danger, 0) => format!("{}可能导致游戏终止。", things(danger)),
        (danger, look) => format!(
            "{}可能导致游戏终止，另有 {}值得留意。",
            things(danger),
            if look == 1 { "1 项".to_owned() } else { format!("{look} 项") }
        ),
    }
}

fn check(id: &str, name: &'static str, state: State, value: impl Into<String>) -> Check {
    Check {
        id: id.to_owned(),
        state,
        name,
        value: value.into(),
        advice: String::new(),
        help: None,
        on_home: false,
    }
}

impl Check {
    fn advise(mut self, advice: impl Into<String>, help: impl Into<Option<Help>>) -> Self {
        self.advice = advice.into();
        self.help = help.into();
        self
    }
    fn said_on_home(mut self) -> Self {
        self.on_home = true;
        self
    }
}

/// Whole gigabytes, rounded down: what is left is not to sound like more.
fn gb(bytes: u64) -> String {
    match bytes >> 30 {
        0 => "不足 1 GB".to_owned(),
        n => format!("{n} GB"),
    }
}

const PAGE_FILE_STEPS: &str = "游玩前请关闭占用内存较多的大型程序。要彻底解决，请让 Windows 自动管理页面文件（用于存放内存放不下的数据）的大小：在打开的页面上依次选择“高级系统设置”→“性能”下的“设置”→“高级”→虚拟内存下的“更改”，勾选“自动管理所有驱动器的分页文件大小”，然后重启电脑。";

/// What Windows can still hand out: the commit limit, with what the page files can grow
/// by. A run that reaches it crashes, however much memory looks free.
fn memory_left(reading: &Reading) -> Check {
    const ID: &str = "memory-left";
    const NAME: &str = "游戏可用内存余量";
    let (Some(commit), Some(files)) = (reading.commit, reading.page_files.as_deref()) else {
        return check(ID, NAME, State::Unknown, "Windows 未提供该信息。");
    };
    let free_for = |letter| reading.page_drive_free(letter);
    let room = commit_room_mib(commit, files, free_for);
    let found = page_file_advice(Some(commit), Some(files), None, free_for);
    let left = match room >> 10 {
        0 => "不足 1 GB".to_owned(),
        n => format!("约 {n} GB"),
    };
    let value = format!("剩余 {left}。游戏约需 {} GB。", RUN_COMMIT_MIB >> 10);
    if let Some(tight) = found.tight {
        let state = if room < RUN_COMMIT_LEAST_MIB { State::Danger } else { State::Look };
        let check = check(ID, NAME, state, value);
        return match found.disk_fix {
            Some(drive) => {
                // The page file leaves a part of the drive free: that has to be there too.
                let missing = (larp_pccheck::PAGE_FILE_DRIVE_RESERVE)
                    .saturating_sub(free_for(drive).unwrap_or(0))
                    .div_ceil(1 << 30);
                check.advise(
                    format!(
                        "内存耗尽时游戏会崩溃。Windows 无法再分配更多内存，因为 {}: 盘空间过满，页面文件（用于存放内存放不下的数据）无法扩展。请在该盘释放约 {} GB 空间，或在游玩前关闭大型程序。",
                        char::from(drive),
                        tight.short_gib + missing
                    ),
                    Help::Windows(WindowsPage::Storage),
                )
            }
            None => check.advise(
                format!("内存耗尽时游戏会崩溃。{PAGE_FILE_STEPS}"),
                Help::Windows(WindowsPage::About),
            ),
        };
    }
    if let Some(low) = found.low_disk {
        return check(ID, NAME, State::Look, value).advise(
            format!(
                "目前内存还够用。但再打开更多程序时，Windows 无法继续分配内存，因为 {}: 盘仅剩 {} 可用空间。请在该盘释放一些空间。",
                char::from(low.drive),
                timefmt::size(low.free_mib << 20)
            ),
            Help::Windows(WindowsPage::Storage),
        );
    }
    check(ID, NAME, State::Fine, value)
}

fn ram(sys: &SystemInfo) -> Check {
    const NAME: &str = "电脑内存（RAM）";
    let sold = (sys.ram_mb + 512) >> 10;
    match sold {
        0 => check("ram", NAME, State::Unknown, "系统未提供该信息。"),
        1..=16 => check("ram", NAME, State::Look, format!("{sold} GB")).advise(
            "使用 16 GB 内存的玩家反馈，当其他程序占用一部分内存时，游玩一两个小时后会崩溃。游玩前请关闭浏览器和叠加层软件。",
            None,
        ),
        _ => check("ram", NAME, State::Fine, format!("{sold} GB")),
    }
}

fn ram_speed(reading: &Reading) -> Check {
    const ID: &str = "ram-speed";
    const NAME: &str = "内存速度";
    match reading.ram_speed {
        None => check(ID, NAME, State::Unknown, "电脑未提供该信息。"),
        Some(RamSpeed::At(speed)) => check(ID, NAME, State::Fine, format!("{speed} MT/s")),
        Some(RamSpeed::Below { configured, rated }) => check(
            ID,
            NAME,
            State::Look,
            format!("{configured} MT/s，而其规格为 {rated} MT/s"),
        )
        .advise(
            "内存运行偏慢会损失帧数。请在电脑 BIOS 中开启内存配置文件（通常称为 XMP 或 EXPO），具体位置见主板说明书。许多笔记本电脑不提供此选项。",
            None,
        ),
    }
}

/// The card the checks are for. Where the PC has another one the player is told which:
/// LARP takes the one that Windows calls the fastest, and this is the launcher's guess at it.
fn card_line(gpu: &GpuInfo) -> String {
    let used = gpu.summary();
    let others: Vec<String> = gpu
        .adapters
        .iter()
        .skip(1)
        .map(|a| match (a.vram + (1 << 29)) >> 30 {
            0 => a.name.clone(),
            gb => format!("{}（{gb} GB）", a.name),
        })
        .collect();
    if others.is_empty() {
        return used;
    }
    format!("{used}。此电脑还有 {}；游戏应会使用第一块显卡", others.join(" 和 "))
}

fn card(facts: &Facts) -> Check {
    const ID: &str = "card";
    const NAME: &str = "显卡";
    let value = card_line(facts.gpu);
    let Some(card) = facts.gpu.primary() else {
        return check(ID, NAME, State::Unknown, format!("{value}。"));
    };
    let Some(hardware) = recommend::hardware(card, facts.sys, None, facts.os) else {
        return check(ID, NAME, State::Unknown, format!("{value}。其显存容量未知。"));
    };
    let unsupported = recommend::no_settings(&larp_recommend::propose(&hardware, None).advice);
    if !unsupported.is_empty() {
        return check(ID, NAME, State::Look, value).advise(unsupported, None);
    }
    if !facts.small_card_on
        && let Some(gb) = facts.gpu.small_card_profile_gb()
    {
        return check(ID, NAME, State::Look, value)
            .advise(
                format!("游戏会很快占满 {gb} GB 显存，随后变得非常卡顿。推荐设置可将其控制在显存范围内。"),
                Help::Recommended,
            )
            .said_on_home();
    }
    if let Some(advice) = facts.gpu.console_advice(facts.console) {
        return check(ID, NAME, State::Look, value)
            .advise(advice.trim_start_matches("Note: "), Help::Recommended)
            .said_on_home();
    }
    check(ID, NAME, State::Fine, value)
}

/// The version as the maker counts it: NVIDIA's `610.47` is the end of Windows'
/// `32.0.16.1047`.
fn driver_version(vendor: Vendor, version: &str) -> String {
    if vendor == Vendor::Nvidia {
        let mut parts = version.rsplit('.').map(|p| p.parse::<u32>().ok());
        if let (Some(Some(last @ 0..10_000)), Some(Some(before)), Some(Some(_))) =
            (parts.next(), parts.next(), parts.next())
        {
            let number = before % 10 * 10_000 + last;
            return format!("{}.{:02}", number / 100, number % 100);
        }
    }
    version.to_owned()
}

fn driver(facts: &Facts) -> Check {
    const ID: &str = "driver";
    const NAME: &str = "显卡驱动";
    let Some(card) = facts.gpu.primary() else {
        return check(ID, NAME, State::Unknown, "Windows 未提供该信息。");
    };
    let version = match driver_version(card.vendor, card.driver.trim()) {
        v if v.is_empty() => "版本未知".to_owned(),
        v => format!("版本 {v}"),
    };
    let known = facts
        .reading
        .driver_date
        .filter(|date| (FIRST_DRIVER..=facts.now + DAY).contains(date));
    let Some(date) = known else {
        return check(ID, NAME, State::Unknown, format!("{version}。其发布时间未知。"));
    };
    let value = format!("{version}，发布日期 {}", &timefmt::date_time(date)[..10]);
    if facts.now.saturating_sub(date) <= OLD_DRIVER_DAYS * DAY {
        return check(ID, NAME, State::Fine, value);
    }
    let page = match card.vendor {
        Vendor::Nvidia => Some("https://www.nvidia.com/en-us/drivers/"),
        Vendor::Amd => Some("https://www.amd.com/en/support/download/drivers.html"),
        Vendor::Intel => Some("https://www.intel.com/content/www/us/en/download-center/home.html"),
        Vendor::Unknown => None,
    };
    check(ID, NAME, State::Look, value).advise(
        "此驱动已超过一年未更新。新驱动会修复崩溃问题。请从显卡厂商处安装最新驱动。",
        page.map(Help::Driver),
    )
}

/// Whether the processor writes into the card's memory directly, which takes Resizable BAR
/// and, before Windows 11 24H2, Developer Mode. Not for graphics built into the processor.
fn card_reach(facts: &Facts) -> Option<Check> {
    const ID: &str = "resizable-bar";
    const NAME: &str = "直接访问显卡内存";
    facts.gpu.primary().filter(|card| card.is_discrete())?;
    let Some(window) = facts.reading.card_window else {
        return Some(check(ID, NAME, State::Unknown, "Windows 未说明。"));
    };
    if !larp_pccheck::resizable_bar(window) {
        return Some(check(ID, NAME, State::Look, "Resizable BAR 未开启").advise(
            "开启后 LARP 可以直接写入显卡内存，无需绕行。请在电脑 BIOS 中开启，它可能被称为 Resizable BAR、Smart Access Memory 或 Above 4G Decoding；具体位置见主板说明书。较旧的显卡和许多笔记本电脑不支持此功能，游戏没有它也能运行。",
            None,
        ));
    }
    let on = "Resizable BAR 已开启";
    Some(match (windows_build(&facts.sys.os), facts.reading.developer_mode) {
        (Some(build), _) if build >= larp_pccheck::CARD_MEMORY_FROM_BUILD => check(ID, NAME, State::Fine, on),
        (Some(_), Some(true)) => check(ID, NAME, State::Fine, format!("{on}，且开发者模式也已开启")),
        (Some(_), Some(false)) => check(ID, NAME, State::Look, format!("{on}，但 Windows 的开发者模式未开启"))
            .advise(
                "你的 Windows 仅允许 LARP 在开发者模式下使用 Resizable BAR。请在打开的页面中开启“开发者模式”。Windows 11 24H2 及更新版本不需要此项。",
                Help::Windows(WindowsPage::Developers),
            ),
        _ => check(ID, NAME, State::Unknown, format!("{on}。尚不清楚你的 Windows 是否允许 LARP 使用它。")),
    })
}

fn shader_heap(heap: &Heap) -> Option<Check> {
    const ID: &str = "shader-heap";
    const NAME: &str = "NVIDIA 着色器堆";
    Some(match heap {
        Heap::NotForThisCard => return None,
        Heap::NotInstalled => check(ID, NAME, State::Unknown, "安装 LARP 后即可检测。"),
        Heap::Asking => check(ID, NAME, State::Unknown, "正在询问 NVIDIA 驱动…"),
        Heap::Failed => check(ID, NAME, State::Unknown, "NVIDIA 驱动未提供该信息。"),
        Heap::Known { too_small: false, line } => check(ID, NAME, State::Fine, line.as_str()),
        Heap::Known { too_small: true, line } => check(ID, NAME, State::Look, line.as_str())
            .advise(
                "该设置只需设置一次，可在“设置”中获取对应命令。执行时 Windows 会要求管理员权限。",
                Help::ShaderHeap,
            )
            .said_on_home(),
    })
}

fn shader_cache(facts: &Facts) -> Option<Check> {
    const ID: &str = "shader-cache";
    const NAME: &str = "NVIDIA 着色器缓存";
    if facts.heap == Heap::NotForThisCard {
        return None;
    }
    let small = |value: String| {
        check(ID, NAME, State::Look, value).advise(
            "放不下的着色器会被重新生成，在菜单中会耗时并可能卡顿。请在 NVIDIA 控制面板的“管理 3D 设置”→“全局设置”→“着色器缓存大小”中选择更大的上限；如果磁盘空间充足，可选择“无限制”。",
            None,
        )
    };
    Some(match facts.shader_cache {
        None => check(ID, NAME, State::Unknown, "未询问 NVIDIA 驱动，或驱动未提供该信息。"),
        Some(CacheLimit::Unlimited) => check(ID, NAME, State::Fine, "无限制"),
        Some(CacheLimit::Driver) => check(ID, NAME, State::Fine, "驱动默认上限"),
        Some(CacheLimit::Mb(0)) => small("已关闭".to_owned()),
        Some(CacheLimit::Mb(mb)) if mb < SHADER_CACHE_ENOUGH_MB => {
            small(format!("限制为 {}", timefmt::size(u64::from(mb) << 20)))
        }
        Some(CacheLimit::Mb(mb)) => check(
            ID,
            NAME,
            State::Fine,
            format!("最高 {}", timefmt::size(u64::from(mb) << 20)),
        ),
    })
}

/// One check per drive, however many of the folders are on it.
fn drives(reading: &Reading) -> Vec<Check> {
    let mut found: Vec<(&Drive, Vec<Role>)> = Vec::new();
    for (role, drive) in &reading.drives {
        match found.iter_mut().find(|(d, _)| d.id == drive.id) {
            Some((_, roles)) => roles.push(*role),
            None => found.push((drive, vec![*role])),
        }
    }
    if found.is_empty() {
        return vec![check(
            "drives",
            "游戏所在磁盘",
            State::Unknown,
            "未知。",
        )];
    }
    found.iter().map(|(drive, roles)| one_drive(drive, roles)).collect()
}

fn one_drive(drive: &Drive, roles: &[Role]) -> Check {
    let labels: Vec<&str> = roles.iter().map(|r| r.label()).collect();
    let with = match labels.split_last() {
        Some((last, [])) => (*last).to_owned(),
        Some((last, before)) => format!("{} 和 {last}", before.join(", ")),
        None => String::new(),
    };
    let place = drive
        .letter
        .map_or("用于".to_owned(), |l| format!("{}: 盘用于", char::from(l)));
    let kind = match drive.kind {
        Some(DriveKind::Ssd) => "固态硬盘",
        Some(DriveKind::HardDisk) => "机械硬盘",
        None => "Windows 未说明是否为固态硬盘",
    };
    let free = drive.free.map_or("可用空间未知".to_owned(), |f| {
        format!("{} 可用", gb(f))
    });
    let value = format!("{place} {with}。{kind}，{free}。");
    let id = format!("drive-{}", drive.letter.map_or("x".to_owned(), |l| char::from(l).to_string()));
    let check = |state| check(&id, "磁盘", state, value.clone());
    let less_than = |need: u64| drive.free.is_some_and(|f| f < need);
    // Played from: what is read while the game runs.
    let played = roles.iter().any(|r| *r != Role::Saves);
    let mut advice = Vec::new();
    let mut state = State::Look;
    if roles.contains(&Role::Saves) && less_than(SAVES_NEED) {
        state = State::Danger;
        advice.push("下一次存档可能已无法写入此处。游玩前请释放一些空间。");
    } else if roles.contains(&Role::Cache) && less_than(CACHE_KEEPS_FREE) {
        advice.push("该盘可用空间不足 10 GB 时，LARP 将不再预载更多纹理，可能导致卡顿。请释放一些空间。");
    }
    let full = !advice.is_empty();
    if played && drive.kind == Some(DriveKind::HardDisk) {
        advice.push("装在机械硬盘上时，首次启动耗时长、纹理加载慢，游戏还可能停顿一秒以上。如果有固态硬盘，请将游戏、LARP 和缓存移到固态硬盘。");
    }
    if !advice.is_empty() {
        let help = full.then_some(Help::Windows(WindowsPage::Storage));
        return check(state).advise(advice.join(" "), help);
    }
    if drive.free.is_none() || (played && drive.kind.is_none()) {
        return check(State::Unknown);
    }
    check(State::Fine)
}

/// The build in the text of [`SystemInfo::os`]; `None` when it has none.
fn windows_build(os: &str) -> Option<u32> {
    let (_, rest) = os.split_once("(build ")?;
    rest.split_once(')')?.0.parse().ok().filter(|build| *build != 0)
}

fn windows(sys: &SystemInfo) -> Check {
    const ID: &str = "windows";
    const NAME: &str = "Windows";
    match windows_build(&sys.os) {
        None => check(ID, NAME, State::Unknown, "版本未知。"),
        Some(build) if build < OLDEST_WINDOWS => {
            check(ID, NAME, State::Look, sys.os.as_str()).advise(
                "LARP 自带较新的 DirectX 组件，需要 Windows 10 1909 或更高版本。请安装 Windows 更新。",
                Help::Windows(WindowsPage::Update),
            )
        }
        Some(_) => check(ID, NAME, State::Fine, sys.os.as_str()),
    }
}

fn power(reading: &Reading) -> Check {
    const ID: &str = "power";
    const NAME: &str = "电源计划";
    match reading.power_saver {
        None => check(ID, NAME, State::Unknown, "Windows 未提供该信息。"),
        Some(false) => check(ID, NAME, State::Fine, "节能模式已关闭"),
        Some(true) => check(ID, NAME, State::Look, "节能模式已开启")
            .advise(
                "节能模式会降低处理器速度，游戏可能卡顿。请选择“平衡”或“高性能”。",
                Help::Windows(WindowsPage::Power),
            )
            .said_on_home(),
    }
}
