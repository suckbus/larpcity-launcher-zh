// SPDX-License-Identifier: GPL-3.0-or-later
//! The LARP switches the Settings page offers, as documented in LARP's
//! `docs/environment-variables.md` and `options.ini`. "Default" always means the
//! line is removed and LARP decides; the launcher never invents a value.

use super::Os;
use super::inifile::KeyValueFile;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// `user.env` on Windows, `launch.ini` on Linux. A setting that the F10 menu has
    /// too is written to that menu's own file instead (see `gamesettings`).
    Env,
    /// `options.ini` in the Larp folder.
    Options,
    /// `controls.ini` in the Larp folder. Optional: the game writes it when a control
    /// is changed in its own menu, and the launcher only edits one that exists.
    Controls,
    /// Linux only: `linux.env`, where LARP's start script wants folders named. No
    /// setting is listed under it; `Setting::file_on` chooses it by the key.
    LinuxEnv,
}

/// What LARP's Linux start script (`linux/run.sh`) does with a `LARP_*` switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnLinux {
    /// Passed on from `launch.ini`.
    Used,
    /// A folder: refused in `launch.ini`, read from `linux.env`.
    LinuxEnv,
    /// Not passed on from `launch.ini`, so a line for it there does nothing.
    NotUsed,
}

/// The switches `launch.ini` may set: `LARP_LAUNCH_INI_KEYS` in LARP's
/// `linux/common.sh` as of v1.4, in its order. A line for any other name is skipped
/// there with a warning.
pub const LAUNCH_INI_KEYS: &[&str] = &[
    "LARP_CVV",
    "LARP_D3D12_DRED",
    "LARP_DISPLAY_MODE",
    "LARP_FRAME_GENERATION",
    "LARP_FRAME_GENERATOR",
    "LARP_FRAME_RATE",
    "LARP_GUARD_HOT",
    "LARP_HDR",
    "LARP_HOST_RAM_FLOOR_MB",
    "LARP_KEEP_DRAWN_PIPELINES",
    "LARP_KEEP_GRAPHICS_PIPELINES",
    "LARP_KEEP_WORLD_LOAD",
    "LARP_LANGUAGE",
    "LARP_LOG",
    "LARP_MEMORY_ORPHANS",
    "LARP_NO_TEARING",
    "LARP_PERF_OVERLAY",
    "LARP_PIPELINE_BLOBS",
    "LARP_PIPELINE_HOLD_PRIORITY",
    "LARP_PIPELINE_WAIT_MS",
    "LARP_PRELOAD",
    "LARP_PRELOAD_THREADS",
    "LARP_PROMPTS",
    "LARP_QUAD_VARIANT_WAIT",
    "LARP_RADV_TRANSFER_QUEUE",
    "LARP_REFLEX",
    "LARP_REFLEX_SLEEP",
    "LARP_RESOLUTION",
    "LARP_SHADOW_SHARPNESS",
    "LARP_SHARPENING",
    "LARP_STACKS_AT_KILL",
    "LARP_TEXTURE_DETAIL",
    "LARP_TITLE_MEMORY",
    "LARP_UMA",
    "LARP_UPSCALER",
    "LARP_UPSCALER_SCALE",
    "LARP_WINE_NO_SPARSE",
    "LARP_WORKER_STACK_MB",
];

/// The folders the launcher sets. On Linux they go to `linux.env`, written the way
/// larp.exe is given them (`Z:\home\...`).
pub const LINUX_ENV_KEYS: &[&str] = &[
    "LARP_CACHE_DIR",
    "LARP_DATA_DIR",
    "LARP_DLSS_PATH",
    "LARP_PIPELINE_CACHE_DIR",
];

/// Said beside a setting the Linux start script does not pass on.
pub const NOT_ON_LINUX: &str = "LARP 的 Linux 版本不使用此项。";

pub fn on_linux(key: &str) -> OnLinux {
    if LAUNCH_INI_KEYS.contains(&key) {
        OnLinux::Used
    } else if LINUX_ENV_KEYS.contains(&key) {
        OnLinux::LinuxEnv
    } else {
        OnLinux::NotUsed
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    /// (value written, label shown).
    Choice(&'static [(&'static str, &'static str)]),
    /// Free text with a hint; `validate` says whether a value is acceptable.
    Text {
        hint: &'static str,
        validate: fn(&str) -> bool,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Setting {
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub group: &'static str,
    pub target: Target,
    pub kind: Kind,
    /// What LARP does when the line is absent, in words.
    pub default: &'static str,
    /// Marked in the UI with the word "Experimental", not by colour.
    pub experimental: bool,
}

const ON_OFF: &[(&str, &str)] = &[("1", "开"), ("0", "关")];

fn number_in(v: &str, lo: u32, hi: u32) -> bool {
    v.parse::<u32>().is_ok_and(|n| (lo..=hi).contains(&n))
}
/// The steps the F10 menu has for the two HDR values. The variables take any number;
/// one that is not a step stays where it is and is shown as set by hand.
const PEAK_NITS: &[(&str, &str)] = &[
    ("400", "400"),
    ("600", "600"),
    ("800", "800"),
    ("1000", "1000"),
    ("1500", "1500"),
    ("2000", "2000"),
    ("4000", "4000"),
];
const PAPER_WHITE_NITS: &[(&str, &str)] = &[
    ("80", "80"),
    ("100", "100"),
    ("120", "120"),
    ("150", "150"),
    ("203", "203"),
    ("250", "250"),
    ("300", "300"),
    ("400", "400"),
    ("500", "500"),
];
/// The output sizes LARP has (`resolution` in its `settings.rs`). It refuses any other.
const RESOLUTIONS: &[(&str, &str)] = &[
    ("3840x2160", "3840 x 2160（4K）"),
    ("2560x1440", "2560 x 1440（1440p）"),
    ("1920x1080", "1920 x 1080（1080p）"),
    ("1664x936", "1664 x 936（936p）"),
    ("1280x720", "1280 x 720（720p）"),
    ("5120x1440", "5120 x 1440（超宽 32:9）"),
    ("3440x1440", "3440 x 1440（超宽 21:9）"),
    ("3840x1200", "3840 x 1200（超宽 32:10）"),
    ("2880x1800", "2880 x 1800（16:10）"),
    ("2560x1600", "2560 x 1600（16:10）"),
    ("1920x1200", "1920 x 1200（16:10）"),
    ("1280x800", "1280 x 800（16:10）"),
];
/// LARP's short names for some of those sizes, as a line written by hand or by the
/// first version of this launcher may have them.
const RESOLUTION_NAMES: &[(&str, &str)] = &[
    ("4k", "3840x2160"),
    ("2160p", "3840x2160"),
    ("1440p", "2560x1440"),
    ("1080p", "1920x1080"),
    ("936p", "1664x936"),
    ("720p", "1280x720"),
];
fn memory_budget(v: &str) -> bool {
    v == "default" || number_in(v, 1, 1_048_576)
}
fn folder(v: &str) -> bool {
    !v.trim().is_empty() && !v.contains(['\n', '\r', '"'])
}
fn log_filter(v: &str) -> bool {
    !v.is_empty()
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_:=,".contains(c))
}

const fn s(
    key: &'static str,
    label: &'static str,
    group: &'static str,
    target: Target,
    kind: Kind,
    default: &'static str,
    help: &'static str,
) -> Setting {
    Setting {
        key,
        label,
        help,
        group,
        target,
        kind,
        default,
        experimental: false,
    }
}
const fn x(mut setting: Setting) -> Setting {
    setting.experimental = true;
    setting
}

pub const GROUP_DISPLAY: &str = "显示";
pub const GROUP_UPSCALING: &str = "超分辨率与帧生成";
pub const GROUP_PERFORMANCE: &str = "性能";
pub const GROUP_INPUT: &str = "输入";
pub const GROUP_MODS: &str = "模组与安全";
pub const GROUP_DIAGNOSTICS: &str = "诊断";
pub const GROUP_CONTROLS: &str = "操控文件（controls.ini）";

pub const SETTINGS: &[Setting] = &[
    s(
        "frame_rate",
        "帧率目标",
        GROUP_DISPLAY,
        Target::Options,
        Kind::Choice(&[("30", "30"), ("40", "40"), ("60", "60")]),
        "新安装包中为 60",
        "游戏的目标帧率（帧/秒）。每次启动都会按此设置，因此 F10 菜单无法更改：请在这里修改。",
    ),
    s(
        "LARP_RESOLUTION",
        "分辨率",
        GROUP_DISPLAY,
        Target::Env,
        Kind::Choice(RESOLUTIONS),
        "游戏自身设置",
        "启动时的输出分辨率。以下为 LARP 支持的全部尺寸。",
    ),
    s(
        "LARP_DISPLAY_MODE",
        "窗口模式",
        GROUP_DISPLAY,
        Target::Env,
        Kind::Choice(&[
            ("windowed", "窗口化"),
            ("borderless", "无边框全屏"),
        ]),
        "windowed",
        "无边框模式铺满显示器且没有边框。游玩时按 Alt+Enter 切换。",
    ),
    s(
        "LARP_TEARING",
        "允许撕裂",
        GROUP_DISPLAY,
        Target::Env,
        Kind::Choice(ON_OFF),
        "on",
        "开启后每个帧会立即显示，这是 G-SYNC 和 FreeSync 所需要的。关闭后可避免画面在屏幕中部发生撕裂变化。需要 LARP v1.4.1 或更新版本。",
    ),
    s(
        "LARP_HDR",
        "HDR10 输出",
        GROUP_DISPLAY,
        Target::Env,
        Kind::Choice(ON_OFF),
        "off",
        "需要在 Windows 中开启 HDR。",
    ),
    s(
        "LARP_HDR_MAX_NITS",
        "HDR 峰值亮度（尼特）",
        GROUP_DISPLAY,
        Target::Env,
        Kind::Choice(PEAK_NITS),
        "读取自显示器",
        "HDR10 模式下向游戏报告的峰值亮度。",
    ),
    s(
        "LARP_HDR_PAPER_WHITE",
        "HDR 界面亮度（尼特）",
        GROUP_DISPLAY,
        Target::Env,
        Kind::Choice(PAPER_WHITE_NITS),
        "150",
        "开启 HDR10 时 HUD 和菜单的亮度。",
    ),
    x(s(
        "LARP_DEPTH_OF_FIELD",
        "景深",
        GROUP_DISPLAY,
        Target::Env,
        Kind::Choice(ON_OFF),
        "on",
        "游玩和过场动画中，对焦范围之外的模糊效果。关闭后整个画面都保持清晰。更改从下次启动游戏起生效。",
    )),
    s(
        "LARP_PERF_OVERLAY",
        "性能面板",
        GROUP_DISPLAY,
        Target::Env,
        Kind::Choice(&[("mini", "小型"), ("1", "中"), ("full", "大"), ("0", "关")]),
        "off",
        "在画面一角显示帧率和帧时间。游玩时可按 F9 切换。",
    ),
    s(
        "LARP_PANEL_OPACITY",
        "性能面板：背景",
        GROUP_DISPLAY,
        Target::Env,
        Kind::Choice(&[
            ("0", "0%（无）"),
            ("25", "25%"),
            ("50", "50%"),
            ("75", "75%"),
            ("100", "100%（不透明）"),
        ]),
        "50%",
        "性能面板背后背景的不透明程度。",
    ),
    s(
        "LARP_PANEL_COLOR",
        "性能面板：颜色",
        GROUP_DISPLAY,
        Target::Env,
        Kind::Choice(&[
            ("black", "黑色"),
            ("plum", "梅紫"),
            ("graphite", "石墨灰"),
            ("navy", "藏青"),
            ("petrol", "石油蓝"),
            ("forest", "森林绿"),
            ("wine", "酒红"),
            ("violet", "紫罗兰"),
            ("brown", "棕色"),
            ("midnight", "午夜蓝"),
        ]),
        "black",
        "性能面板背后背景的颜色。",
    ),
    s(
        "LARP_UPSCALER",
        "超分辨率",
        GROUP_UPSCALING,
        Target::Env,
        Kind::Choice(&[
            ("dlss", "NVIDIA DLSS"),
            ("fsr", "AMD FSR"),
            ("dittosr", "DittoSR"),
            ("xess", "Intel XeSS"),
            ("off", "关闭（使用游戏自身设置）"),
        ]),
        "可用时使用 DLSS，否则使用 FSR",
        "你可以在这里或 F10 中选择超分辨率实现。已包含 Intel XeSS。如果缺少 bin/xess/libxess.dll，请重新解压 FULL 包。",
    ),
    s(
        "LARP_UPSCALER_SCALE",
        "超分辨率质量",
        GROUP_UPSCALING,
        Target::Env,
        Kind::Choice(&[
            ("native", "原生"),
            ("ultra quality", "超高质量"),
            ("quality", "质量"),
            ("balanced", "均衡"),
            ("performance", "性能"),
            ("ultra performance", "超高性能"),
        ]),
        "performance",
        "超分辨率工作时的渲染尺寸。质量越高，帧率越低。",
    ),
    s(
        "LARP_FRAME_GENERATION",
        "帧生成",
        GROUP_UPSCALING,
        Target::Env,
        Kind::Choice(&[
            ("off", "关"),
            ("2x", "2x"),
            ("3x", "3x"),
            ("4x", "4x"),
            ("5x", "5x"),
            ("6x", "6x"),
        ]),
        "off",
        "在游戏帧之间生成的画面。需要支持该功能的超分辨率。",
    ),
    s(
        "LARP_FRAME_GENERATOR",
        "帧生成器",
        GROUP_UPSCALING,
        Target::Env,
        Kind::Choice(&[
            ("dlss", "NVIDIA DLSS"),
            ("fsr", "AMD FSR"),
            ("mvfg", "MVFG"),
            ("ditto", "Ditto"),
            ("xess", "XeSS"),
        ]),
        "可运行时使用 DLSS，否则使用 FSR",
        "生成额外帧的实现。已包含 XeSS，重启后生效。",
    ),
    s(
        "LARP_FG_BACKEND",
        "DLSS 帧生成后端",
        GROUP_UPSCALING,
        Target::Env,
        Kind::Choice(&[
            ("ngx", "NGX（LARP 自带）"),
            ("streamline", "NVIDIA Streamline"),
        ]),
        "当 MFG Unlocker 或 OptiScaler 需要时使用 Streamline，否则使用 NGX",
        "Streamline 需要 bin\\streamline 目录中的 Streamline 文件。",
    ),
    s(
        "LARP_REFLEX",
        "NVIDIA Reflex",
        GROUP_UPSCALING,
        Target::Env,
        Kind::Choice(&[("on", "开"), ("boost", "开启 + 加速"), ("off", "关")]),
        "on",
        "低延迟模式。“加速”还会让显卡保持最高频率。",
    ),
    s(
        "LARP_MFG_UNLOCKER",
        "多帧生成解锁器",
        GROUP_UPSCALING,
        Target::Env,
        Kind::Choice(ON_OFF),
        "LARP 文件夹中存在 MFG Unlocker 时开启，否则关闭",
        "LARP 内置的解锁器，可在受支持的 NVIDIA 显卡上启用 2 倍至 6 倍帧生成。关闭后也会阻止加载 LARP 文件夹中的 MFG Unlocker 文件。",
    ),
    s(
        "LARP_LAMP_SHADOW_REACH",
        "灯光阴影距离",
        GROUP_PERFORMANCE,
        Target::Env,
        Kind::Choice(&[("1", "关"), ("1.5", "1.5x"), ("2", "2x"), ("2.5", "2.5x")]),
        "off",
        "灯光在多远范围内仍保留清晰阴影。数值越高，附近灯光较多时会损失一些帧率，但不会占用显存。",
    ),
    s(
        super::gamesettings::SMALL_CARD,
        "小型显卡配置",
        GROUP_PERFORMANCE,
        Target::Env,
        Kind::Choice(ON_OFF),
        "off",
        "适用于 6 GB 及以下显存的显卡：以 Series S 模式、1280x720、较低纹理、更短视距和一半车辆运行。你自己的设置会保留，关闭后恢复。需要 LARP v1.4-rc.4 或更新版本。",
    ),
    s(
        "stream_budget",
        "纹理与模型流式加载（MiB）",
        GROUP_PERFORMANCE,
        Target::Options,
        Kind::Text {
            hint: "default，或按 MiB 填写的数值（如 2000）",
            validate: memory_budget,
        },
        "default",
        "仅限制流式加载的纹理和模型。手动填写会取代自动分配的大小，且无法超过游戏原有的内存池。如需限制整张显卡，请使用“总显存预算”。",
    ),
    s(
        "card_budget",
        "总显存预算（MiB）",
        GROUP_PERFORMANCE,
        Target::Options,
        Kind::Text {
            hint: "default，或按 MiB 填写的数值（如 12288）",
            validate: memory_budget,
        },
        "default",
        "在 LARP 1.4.1 及更新版本中，如果该值低于系统预算，会降低整体显存预算。12 GiB 显存请填 12288。必要资源占用可能超过该值。保持 default 则由 F10 或系统决定。",
    ),
    x(s(
        "LARP_VRAM_RESERVE",
        "保持显存常驻",
        GROUP_PERFORMANCE,
        Target::Env,
        Kind::Choice(ON_OFF),
        "off",
        "请求 Windows 保持游戏的显存常驻。仅在包含此功能的构建中生效。",
    )),
    s(
        "LARP_PRELOAD_THREADS",
        "着色器编译线程",
        GROUP_PERFORMANCE,
        Target::Env,
        Kind::Choice(&[
            ("low", "低"),
            ("medium", "中"),
            ("high", "高"),
            ("max", "最高"),
        ]),
        "根据处理器和内存自动决定",
        "后台编译着色器和管线的工作线程数。",
    ),
    s(
        "LARP_PIPELINE_CACHE_DIR",
        "管线缓存文件夹",
        GROUP_PERFORMANCE,
        Target::Env,
        Kind::Text {
            hint: "高速磁盘上的文件夹",
            validate: folder,
        },
        "cache 文件夹内的 pipelines",
        "只把已编译的管线缓存（可达数 GB）移到其他磁盘。",
    ),
    s(
        "LARP_CONTROLS",
        "操控方式",
        GROUP_INPUT,
        Target::Env,
        Kind::Choice(&[
            ("auto", "自动"),
            ("mnk", "键盘和鼠标"),
            ("direct", "键盘和鼠标（直接绑定）"),
            ("pad", "仅手柄"),
        ]),
        "自动",
        "自动：跟随上次使用的设备。",
    ),
    s(
        "LARP_PROMPTS",
        "按键提示",
        GROUP_INPUT,
        Target::Env,
        Kind::Choice(&[
            ("auto", "自动"),
            ("keys", "键盘按键"),
            ("xbox", "Xbox"),
            ("playstation", "PlayStation"),
            ("nintendo", "Nintendo"),
        ]),
        "自动",
        "游戏显示的按键图标样式。",
    ),
    s(
        "LARP_MOUSE_SENS",
        "鼠标灵敏度",
        GROUP_INPUT,
        Target::Env,
        Kind::Text {
            hint: "一个数字，例如 1.0",
            validate: |v| v.parse::<f32>().is_ok_and(|f| f > 0.0 && f <= 20.0),
        },
        "1.0",
        "视角旋转的鼠标倍率。",
    ),
    s(
        "LARP_MOUSE_INVERT_Y",
        "反转鼠标 Y 轴",
        GROUP_INPUT,
        Target::Env,
        Kind::Choice(ON_OFF),
        "off",
        "上下反转鼠标视角。",
    ),
    s(
        "LARP_DS_TRIGGERS",
        "DualSense 自适应扳机",
        GROUP_INPUT,
        Target::Env,
        Kind::Choice(ON_OFF),
        "连接 PlayStation 手柄时开启",
        "DualSense 手柄的自适应扳机和灯条。",
    ),
    s(
        "LARP_NO_MODS",
        "不加载模组启动",
        GROUP_MODS,
        Target::Env,
        Kind::Choice(&[("1", "开（不加载模组）"), ("0", "关")]),
        "off",
        "跳过模组文件夹中的所有 .dll 和 .asi，且不重命名任何文件。",
    ),
    s(
        "LARP_SAFE_MODE",
        "安全模式",
        GROUP_MODS,
        Target::Env,
        Kind::Choice(ON_OFF),
        "ask after a crash",
        "开启后以窗口模式启动，不加载模组且不启用帧生成。关闭后崩溃后不显示恢复提示。",
    ),
    s(
        "LARP_CRASH_DUMP",
        "崩溃转储",
        GROUP_DIAGNOSTICS,
        Target::Env,
        Kind::Choice(&[("small", "小型"), ("full", "完整（较大）"), ("0", "关")]),
        "small",
        "游戏崩溃时 LARP 在 crashes.log 旁写入的内容。",
    ),
    s(
        "LARP_D3D12_DRED",
        "设备丢失详情",
        GROUP_DIAGNOSTICS,
        Target::Env,
        Kind::Choice(ON_OFF),
        "off",
        "显卡设备丢失时记录每个命令列表停在哪条命令。会略微降低性能。",
    ),
    s(
        "LARP_LOG",
        "日志过滤",
        GROUP_DIAGNOSTICS,
        Target::Env,
        Kind::Text {
            hint: "info, or larp_loader=trace,info",
            validate: log_filter,
        },
        "info",
        "写入 play.log 的详细程度。",
    ),
    s(
        "LARP_LOG_FRAME_TIMES",
        "记录帧时间",
        GROUP_DIAGNOSTICS,
        Target::Env,
        Kind::Choice(ON_OFF),
        "off",
        "在每 5 秒的帧报告中加入每帧的间隔。",
    ),
    s(
        "profile",
        "键鼠布局",
        GROUP_CONTROLS,
        Target::Controls,
        Kind::Choice(&[
            ("classic", "经典 PC"),
            ("modern", "现代 PC"),
            ("custom", "自定义（你自己的按键绑定）"),
        ]),
        "classic",
        "等同于游戏内 F10 → 操控中的选项。具体按键绑定需在该菜单中编辑。",
    ),
    s(
        "sensitivity",
        "鼠标灵敏度（文件）",
        GROUP_CONTROLS,
        Target::Controls,
        Kind::Text {
            hint: "一个数字，0.05 到 10",
            validate: |v| v.parse::<f32>().is_ok_and(|f| (0.05..=10.0).contains(&f)),
        },
        "LARP_MOUSE_SENS，否则为 1.0",
        "controls.ini 中的这一行优先于“输入”组中含义相同的开关。",
    ),
    s(
        "invert_y",
        "反转鼠标 Y 轴（文件）",
        GROUP_CONTROLS,
        Target::Controls,
        Kind::Choice(ON_OFF),
        "LARP_MOUSE_INVERT_Y，否则关闭",
        "优先于“输入”组中的开关。",
    ),
    s(
        "wheel_invert",
        "反转鼠标滚轮",
        GROUP_CONTROLS,
        Target::Controls,
        Kind::Choice(ON_OFF),
        "off",
        "反转武器轮盘和电台轮盘的滚轮方向。",
    ),
    s(
        "vehicle_auto_center",
        "载具镜头自动回正",
        GROUP_CONTROLS,
        Target::Controls,
        Kind::Choice(&[
            ("1", "开（游戏默认行为）"),
            ("0", "关（镜头保持在你留下的位置）"),
        ]),
        "由启动预设决定",
        "游玩时按 F8 循环切换。",
    ),
    s(
        "keyboard_driving",
        "键盘驾驶",
        GROUP_CONTROLS,
        Target::Controls,
        Kind::Choice(ON_OFF),
        "经典 PC 下开启",
        "驾驶时 W/S 为油门和刹车，A/D 转向，空格为手刹。",
    ),
    s(
        "smooth_steering",
        "渐进式键盘转向",
        GROUP_CONTROLS,
        Target::Controls,
        Kind::Choice(ON_OFF),
        "经典 PC 下开启",
        "A/D 会渐进转动方向盘，而不是立即打满。",
    ),
    s(
        "smooth_throttle",
        "渐进式键盘油门与刹车",
        GROUP_CONTROLS,
        Target::Controls,
        Kind::Choice(ON_OFF),
        "off",
        "驾驶时油门和刹车会渐进施加，而不是立即到底。",
    ),
    s(
        "flight_mouse",
        "鼠标飞行控制",
        GROUP_CONTROLS,
        Target::Controls,
        Kind::Choice(ON_OFF),
        "off",
        "在驾驶座中用鼠标控制俯仰和滚转。",
    ),
];

pub fn groups() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for setting in SETTINGS {
        if !out.contains(&setting.group) {
            out.push(setting.group);
        }
    }
    out
}

impl Setting {
    pub fn by_key(key: &str) -> Option<&'static Setting> {
        SETTINGS.iter().find(|s| s.key == key)
    }
    /// The file this setting is written to on `os`; `None` where LARP would not
    /// read it from any file the launcher writes.
    pub fn file_on(&self, os: Os) -> Option<Target> {
        match (os, self.target) {
            (Os::Linux, Target::Env) => match on_linux(self.key) {
                OnLinux::Used => Some(Target::Env),
                OnLinux::LinuxEnv => Some(Target::LinuxEnv),
                OnLinux::NotUsed => None,
            },
            (_, target) => Some(target),
        }
    }
    /// Whether `value` may be written for this setting.
    pub fn accepts(&self, value: &str) -> bool {
        match self.kind {
            Kind::Choice(options) => options.iter().any(|(v, _)| *v == value),
            Kind::Text { validate, .. } => !value.contains(['\n', '\r']) && validate(value.trim()),
        }
    }
    /// The label of the current value, or the raw text for something the launcher does not offer.
    pub fn describe(&self, current: Option<&str>) -> String {
        match (current.map(|v| self.full_name(v)), self.kind) {
            (None, _) => format!("默认（{}）", self.default),
            (Some(v), Kind::Choice(options)) => options
                .iter()
                .find(|(o, _)| o.eq_ignore_ascii_case(v))
                .map_or_else(|| format!("{v}（手动设置）"), |(_, l)| (*l).to_owned()),
            (Some(v), Kind::Text { .. }) => v.to_owned(),
        }
    }
    /// The value the list has for `v`: LARP's short names of the output sizes are
    /// written out, everything else is left as it is.
    pub fn full_name<'a>(&self, v: &'a str) -> &'a str {
        if self.key != "LARP_RESOLUTION" {
            return v;
        }
        RESOLUTION_NAMES
            .iter()
            .find(|(short, _)| short.eq_ignore_ascii_case(v.trim()))
            .map_or(v, |(_, full)| *full)
    }
    /// For the output size: said when `value` has another shape than the `screen` and a size
    /// in the list has the screen's own. Without a `value` the picture is 16:9.
    pub fn other_shape(&self, value: Option<&str>, screen: Option<(u32, u32)>) -> Option<String> {
        if self.key != "LARP_RESOLUTION" {
            return None;
        }
        let size = |v: &str| {
            let (w, h) = v.split_once('x')?;
            Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?))
        };
        // Within 3 in 100: 2560 x 1080 and 3840 x 1600 are 3440 x 1440's shape.
        let same = |a: (u32, u32), b: (u32, u32)| {
            let (a, b) = (
                f64::from(a.0) * f64::from(b.1),
                f64::from(b.0) * f64::from(a.1),
            );
            (a - b).abs() <= 0.03 * b
        };
        let screen = screen.filter(|&(w, h)| w > 0 && h > 0)?;
        // A size set by hand is the player's own choice.
        let listed = |v| Some(self.full_name(v)).filter(|v| self.accepts(v));
        let picture = value.map_or(Some((16, 9)), |v| listed(v).and_then(size))?;
        if same(picture, screen) {
            return None;
        }
        let pixels = |(w, h): (u32, u32)| u64::from(w) * u64::from(h);
        let (w, h) = RESOLUTIONS
            .iter()
            .filter_map(|(v, _)| size(v))
            .filter(|&s| same(s, screen))
            .min_by_key(|&s| pixels(s).abs_diff(pixels(screen)))?;
        Some(format!(
            "该分辨率与你的屏幕比例不符（{} x {}）。建议使用 {w} x {h}。",
            screen.0, screen.1
        ))
    }
    /// Writes `value`, or removes the line for `None`. Refuses values LARP would reject.
    pub fn write(&self, file: &mut KeyValueFile, value: Option<&str>) -> Result<(), String> {
        if let Some(v) = value {
            if !self.accepts(v) {
                return Err(format!("{v:?} 不是 {} 可接受的值。", self.label));
            }
        }
        file.set_or_remove(self.key, value.map(str::trim));
        Ok(())
    }
}

/// Removes every line the Settings page manages from `file`: "reset to LARP's defaults".
/// Anything else the player wrote in the file stays.
pub fn reset(file: &mut KeyValueFile, target: Target) -> usize {
    SETTINGS
        .iter()
        .filter(|s| s.target == target)
        .filter(|s| file.remove(s.key))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::inifile::Dialect;
    use std::collections::HashSet;

    #[test]
    fn the_card_budget_is_separate_from_the_stream_budget() {
        let card = Setting::by_key("card_budget").expect("card memory row");
        for os in [Os::Windows, Os::Linux] {
            assert_eq!(card.file_on(os), Some(Target::Options));
        }
        let mut ini = KeyValueFile::parse("stream_budget = 4000\n", Dialect::Ini);
        card.write(&mut ini, Some("12288")).unwrap();
        assert_eq!(ini.get("card_budget").as_deref(), Some("12288"));
        assert_eq!(ini.get("stream_budget").as_deref(), Some("4000"));
        assert!(card.accepts("default") && !card.accepts("0") && !card.accepts("1048577"));
        assert_eq!(reset(&mut ini, Target::Options), 2);
    }

    #[test]
    fn the_table_is_consistent() {
        let mut seen = HashSet::new();
        for st in SETTINGS {
            assert!(seen.insert(st.key), "{} is listed twice", st.key);
            assert!(
                !st.label.is_empty() && !st.help.is_empty() && !st.default.is_empty(),
                "{}",
                st.key
            );
            match st.target {
                Target::Env => assert!(
                    st.key.starts_with("LARP_")
                        && st
                            .key
                            .chars()
                            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                    "{}",
                    st.key
                ),
                Target::Options | Target::Controls => assert!(
                    st.key.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
                    "{}",
                    st.key
                ),
                Target::LinuxEnv => panic!("{}: linux.env is chosen by the key", st.key),
            }
            if let Kind::Choice(options) = st.kind {
                assert!(options.len() >= 2, "{}", st.key);
                assert!(options.iter().all(|(v, l)| st.accepts(v) && !l.is_empty()));
            }
        }
        assert_eq!(groups().len(), 7);
        assert_eq!(SETTINGS.len(), 45);
        for key in [
            "LARP_UPSCALER",
            "LARP_FRAME_GENERATION",
            "LARP_VRAM_RESERVE",
            "LARP_NO_MODS",
            "frame_rate",
            "stream_budget",
        ] {
            assert!(Setting::by_key(key).is_some(), "{key}");
        }
        assert!(Setting::by_key("LARP_VRAM_RESERVE").unwrap().experimental);
    }

    #[test]
    fn linux_takes_each_setting_from_the_file_its_start_script_reads() {
        assert_eq!(LAUNCH_INI_KEYS.len(), 38);
        assert!(LAUNCH_INI_KEYS.is_sorted() && LINUX_ENV_KEYS.is_sorted());
        assert!(LINUX_ENV_KEYS.iter().all(|k| !LAUNCH_INI_KEYS.contains(k)));
        // On Windows every setting is used, each from its own file.
        assert!(
            SETTINGS
                .iter()
                .all(|s| s.file_on(Os::Windows) == Some(s.target))
        );
        let file = |key: &str| Setting::by_key(key).unwrap().file_on(Os::Linux);
        assert_eq!(file("LARP_UPSCALER"), Some(Target::Env));
        assert_eq!(file("frame_rate"), Some(Target::Options));
        assert_eq!(file("profile"), Some(Target::Controls));
        assert_eq!(file("LARP_PIPELINE_CACHE_DIR"), Some(Target::LinuxEnv));
        let unused: Vec<&str> = SETTINGS
            .iter()
            .filter(|s| s.file_on(Os::Linux).is_none())
            .map(|s| s.key)
            .collect();
        assert_eq!(
            unused,
            [
                "LARP_TEARING",
                "LARP_HDR_MAX_NITS",
                "LARP_HDR_PAPER_WHITE",
                "LARP_DEPTH_OF_FIELD",
                "LARP_PANEL_OPACITY",
                "LARP_PANEL_COLOR",
                "LARP_FG_BACKEND",
                "LARP_MFG_UNLOCKER",
                "LARP_LAMP_SHADOW_REACH",
                "LARP_SMALL_CARD",
                "LARP_VRAM_RESERVE",
                "LARP_CONTROLS",
                "LARP_MOUSE_SENS",
                "LARP_MOUSE_INVERT_Y",
                "LARP_DS_TRIGGERS",
                "LARP_NO_MODS",
                "LARP_SAFE_MODE",
                "LARP_CRASH_DUMP",
                "LARP_LOG_FRAME_TIMES",
            ]
        );
        // The folders and the input presets are written outside the table.
        assert_eq!(on_linux("LARP_DATA_DIR"), OnLinux::LinuxEnv);
        assert_eq!(on_linux("LARP_CACHE_DIR"), OnLinux::LinuxEnv);
        for key in [
            "LARP_MOUSE_CAMERA",
            "LARP_KEYBOARD_DRIVING",
            "LARP_VEHICLE_AUTO_CENTER",
        ] {
            assert_eq!(on_linux(key), OnLinux::NotUsed, "{key}");
        }
        assert_eq!(on_linux("LARP_PROMPTS"), OnLinux::Used);
    }

    #[test]
    fn xess_is_a_packaged_choice_and_the_default_stays_with_dlss_or_fsr() {
        let upscaler = Setting::by_key("LARP_UPSCALER").unwrap();
        assert!(upscaler.accepts("xess"));
        assert!(upscaler.help.contains("bin/xess/libxess.dll"));
        assert_eq!(upscaler.default, "可用时使用 DLSS，否则使用 FSR");
    }

    #[test]
    fn a_size_written_by_its_short_name_is_shown_as_the_size_it_is() {
        let res = Setting::by_key("LARP_RESOLUTION").unwrap();
        assert_eq!(res.describe(Some("1440p")), "2560 x 1440（1440p）");
        assert_eq!(res.describe(Some("4K")), "3840 x 2160（4K）");
        assert_eq!(res.describe(Some("3440x1440")), "3440 x 1440（超宽 21:9）");
        // A size LARP does not have is shown as it stands in the file.
        assert_eq!(res.describe(Some("2560x1080")), "2560x1080 (set by hand)");
        for (short, full) in RESOLUTION_NAMES {
            assert!(res.accepts(full), "{short} is {full}, which is not in the list");
        }
        // Only the output sizes have short names.
        let scale = Setting::by_key("LARP_UPSCALER").unwrap();
        assert_eq!(scale.full_name("4k"), "4k");
    }

    #[test]
    fn values_larp_would_reject_are_not_written() {
        let mut f = KeyValueFile::parse("", Dialect::Env);
        let res = Setting::by_key("LARP_RESOLUTION").unwrap();
        for ok in ["3840x2160", "2560x1440", "3440x1440", "2560x1600", "1280x800"] {
            assert!(res.accepts(ok), "{ok}");
        }
        for bad in [
            "big",
            "0x0",
            "1920x",
            "2560x1080",
            "1920x1080\nLARP_NO_MODS=1",
        ] {
            assert!(res.write(&mut f, Some(bad)).is_err(), "{bad}");
        }
        assert_eq!(f.to_string(), "");
        let fg = Setting::by_key("LARP_FRAME_GENERATION").unwrap();
        assert!(fg.write(&mut f, Some("9x")).is_err());
        fg.write(&mut f, Some("2x")).unwrap();
        assert_eq!(f.get("LARP_FRAME_GENERATION").as_deref(), Some("2x"));
        let budget = Setting::by_key("stream_budget").unwrap();
        assert!(
            budget.accepts("default")
                && budget.accepts("2000")
                && !budget.accepts("0")
                && !budget.accepts("lots")
        );
        assert!(
            Setting::by_key("LARP_LOG")
                .unwrap()
                .accepts("larp_loader=trace,info")
        );
        assert!(!Setting::by_key("LARP_LOG").unwrap().accepts("info; rm"));
    }

    #[test]
    fn safe_mode_distinguishes_asking_after_a_crash_from_off() {
        let safe = Setting::by_key("LARP_SAFE_MODE").unwrap();
        let mut file = KeyValueFile::parse("", Dialect::Env);
        safe.write(&mut file, Some("0")).unwrap();
        assert_eq!(file.get(safe.key).as_deref(), Some("0"));
        assert_eq!(safe.describe(file.get(safe.key).as_deref()), "关");
        safe.write(&mut file, None).unwrap();
        assert_eq!(file.get(safe.key), None);
        assert!(safe.describe(None).contains("ask after a crash"));
    }

    #[test]
    fn describes_values_and_resets_only_what_it_manages() {
        let up = Setting::by_key("LARP_UPSCALER").unwrap();
        assert_eq!(
            up.describe(None),
            "Default (DLSS where it is ready, else FSR)"
        );
        assert_eq!(up.describe(Some("FSR")), "AMD FSR");
        assert_eq!(up.describe(Some("3")), "3 (set by hand)");

        let mut env = KeyValueFile::parse(
            "# mine\r\nLARP_UPSCALER=fsr\r\nLARP_HDR=1\r\nLARP_DLSS_PRESET=K\r\nDXVK_HUD=fps\r\n",
            Dialect::Env,
        );
        assert_eq!(reset(&mut env, Target::Env), 2);
        assert_eq!(
            env.to_string(),
            "# mine\r\nLARP_DLSS_PRESET=K\r\nDXVK_HUD=fps\r\n"
        );
        let mut opt = KeyValueFile::parse(
            "; cap\nframe_rate = 40\nstream_budget = 2000\nwave_lanes = 2\n",
            Dialect::Ini,
        );
        assert_eq!(reset(&mut opt, Target::Options), 2);
        assert_eq!(opt.to_string(), "; cap\nwave_lanes = 2\n");
        // Key bindings in controls.ini are the player's: a reset leaves them alone.
        let mut controls = KeyValueFile::parse(
            "profile = custom\r\nsensitivity = 1.4\r\nmove_up = W, UP\r\n",
            Dialect::Ini,
        );
        assert_eq!(reset(&mut controls, Target::Controls), 2);
        assert_eq!(controls.to_string(), "move_up = W, UP\r\n");
    }

    #[test]
    fn a_size_of_another_shape_than_the_screen_names_one_that_fits() {
        let res = Setting::by_key("LARP_RESOLUTION").unwrap();
        let names = |value, screen| {
            let said = res.other_shape(value, Some(screen))?;
            let fits = said.split(").").nth(1).unwrap().trim();
            Some(fits.trim_end_matches(" does.").replace(' ', ""))
        };
        for (value, screen, fits) in [
            (None, (3440, 1440), "3440x1440"),
            (Some("1440p"), (2560, 1080), "3440x1440"),
            (Some("2560x1440"), (3840, 1600), "3440x1440"),
            (Some("3440x1440"), (5120, 1440), "5120x1440"),
            (None, (3840, 1080), "5120x1440"),
            (Some("1920x1080"), (2560, 1600), "2560x1600"),
            (None, (1920, 1200), "1920x1200"),
            // A wide picture on an ordinary screen.
            (Some("5120x1440"), (2560, 1440), "2560x1440"),
        ] {
            assert_eq!(names(value, screen).as_deref(), Some(fits), "{value:?} on {screen:?}");
        }
        for (value, screen) in [
            (None, (3840, 2160)),
            (None, (1366, 768)),
            (Some("3440x1440"), (3440, 1440)),
            (Some("3440x1440"), (2560, 1080)),
            (Some("1920x1200"), (2560, 1600)),
            // No size of the list has these shapes.
            (None, (1024, 768)),
            (None, (1080, 1920)),
            (Some("set by hand"), (3440, 1440)),
            (Some("2560x1080"), (1920, 1080)),
            (Some("1920x0"), (3440, 1440)),
        ] {
            assert_eq!(names(value, screen), None, "{value:?} on {screen:?}");
        }
        assert_eq!(res.other_shape(None, None), None);
        let mode = Setting::by_key("LARP_DISPLAY_MODE").unwrap();
        assert_eq!(mode.other_shape(None, Some((3440, 1440))), None);
    }
}
