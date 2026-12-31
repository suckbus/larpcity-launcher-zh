# v1.4.2 汉化说明（NOTES）

## 上游基线

| 项目 | 值 |
|---|---|
| 项目 | LarpCity / LARP |
| 标签 | `v1.4.2`（2026-12-30 17:23 UTC 发布的 **Stable 正式版**） |
| 提交 | `989b834956470a50ac24864e9414e63c8f294b34` |
| 启动器 | `apps/launcher`（独立 crate `larpcity-launcher` 0.1.0，`edition 2024`，`rust-version 1.98`） |
| 相对 v1.4.1 | 25 个提交；启动器源码 46,978 行 / 92 文件 → 50,098 行 / 96 文件 |
| 依赖变化 | 启动器 `Cargo.toml` 未新增外部依赖；`core/logs.rs` 新增通过 `#[path]` 引用 `crates/larp-core/src/xess_files.rs` |

官方 v1.4.2 启动器仍是全英文硬编码：无语言选项、无中文字符串，内嵌字体只有 Inter（Latin 子集）与 egui 自带字体，没有 CJK 字形。

> 游戏内 F9 / F10 菜单与提示的中文仍是游戏引擎官方自带的。本项目只汉化**桌面启动器**。

## 汉化做法

1. **v1.4.1 词典迁移**：以 v1.4.1 汉化源码为一方、上游 v1.4.1 为基线、上游 v1.4.2 为新版做三方合并：未改动或可自动合并的文件直接沿用 v1.4.1 汉化；13 个有冲突的文件（`core/{download,endreason,install,saves,settings_schema}.rs`、`ui/app{,/disk,/own_settings,/recommend,/setup,/unfinished}.rs`、`ui/views/{home,pages}.rs`）从上游 v1.4.2 原文件重建后套用 v1.4.1 译文并补译新逻辑中的文案。
2. **新增文案补译**：逐文件扫描生产代码中的英文字面量并对照上下文人工翻译，覆盖：
   - 新模块：`core/old_switches.rs`、`ui/app/old_switches.rs`、`ui/views/old_switches.rs`（主页“旧版本自定义开关”提示：显示/隐藏、这些开关的列表、不带这些设置启动、恢复它们、保持略过、备份副本手动处理提示）；`core/download/ranges.rs`；
   - 新增/改写界面：主页旧开关提示条、1% low 说明与“1% low FPS”标签、超分辨率设置新增 **Intel XeSS** 与帧生成器 **XeSS** 的选项及说明、缺失 `shader-replace` 提示改为“版本 → 修复 / FULL 包恢复”、游戏运行时安装恢复/首次设置写入/操控更改提示、取消下载提示；
   - 存档与文件：链接存档导致备份/恢复中止的提示、存档备份前检查错误、`ziputil` 链接或特殊文件提示、旧开关读写与恢复错误提示、日志保存错误提示。
3. **配置取值保护**：`settings_schema.rs` 只译显示字段；与上游 v1.4.2 逐项比对，19 个 `Kind::Choice(&[...])` 块的 78 组 `("value","label")` 首项全部一致，64 个 `LARP_*` 键名一致，`default` / `ask after a crash` / `xess` 等取值保持英文原值；`gamesettings.rs` 新增的 `xess` 映射值未改动。
4. **保留不改**：品牌与产品名、`Series X` / `Series S`、`Windows 10` / `Windows 11`、配置键名/取值、文件名/路径、命令行参数、日志原文与日志解析前缀（如 `bench route:`、`no replacement shaders:`）、failpoint 名称、`gamesettings::NEW_FILE` 文件识别标记（游戏侧 `LAUNCHER_FILE` 需精确匹配英文原文）、`--demo` / `--screenshots` 调试输出。
5. **推荐设置说明**：`assets/locales-zh.json` 沿用 1.4.1 的 43 条（1.4.2 未改动 `recommend.*` 键）。

### 与上游源码的差异

- `git diff`（跟踪文件）：**73 个文件，+1807 / −1776 行**（`v1.4.2/larpcity-launcher-zh-v1.4.2.patch`，521,021 B）。
- 新增文件（未含在纯文本补丁中，均在 `v1.4.2/src/` 与 Release 源码包中）：
  - `apps/launcher/assets/fonts/NotoSansSC-Regular.ttf`（2,293,736 B）
  - `apps/launcher/assets/fonts/NotoSansSC-Bold.ttf`（2,292,420 B）
  - `apps/launcher/assets/fonts/OFL-NotoSansSC.txt`
  - `apps/launcher/assets/locales-zh.json`（43 条推荐设置说明）
- 代码点：`src/ui/theme.rs` 接入 Noto Sans SC 子集；`src/core/recommend.rs` 的 `include_str!` 指向 `assets/locales-zh.json`；`src/core/config.rs` 的 `load_own(..., "settings")` → `"设置"`、`src/core/stats.rs` 的 `"statistics"` → `"统计"`。其余均为字符串字面量内容替换。
- 1.4.2 的 `core/logs.rs` 新增引用 `crates/larp-core/src/xess_files.rs`；独立源码包已附带该文件（及 `crates/larp-game/src/settings_aliases.rs`、`settings_values.rs`）。

### 字体

- 沿用 v1.4.1 的 Noto Sans SC 子集（Regular / Bold，GB2312 + 标点 + 箭头与符号区，SIL OFL 1.1），生成脚本见 `v1.4.2/tools/make_fonts.py`；1.4.2 新译文用字均在子集范围内。

## 构建与验证

环境：Windows + Rust 1.98.1 `x86_64-pc-windows-msvc`（`rust-toolchain.toml`）。

```
cd apps/launcher
cargo build --release      # 通过
```

产物 `target/release/larpcity-launcher.exe`：

- 大小 **11,608,064 B**
- SHA-256 `9b49046887385aecc68b733d6437c11c0a7133b9f3514507d8ad7843c2aa01b7`

界面巡检：`--demo <空目录> --screenshots <输出目录>` 渲染 32 个画面/尺寸/缩放 × 深/浅两套共 **64 张 PNG**，生成并核对：主页、电脑检查页、首次引导、消息通知、存档同步、搜索、设置页等中文显示正常；查看设置页“超分辨率”分区确认新增 XeSS 说明排版正常。

独立源码包：`larpcity-launcher-zh-src.zip`（3,775,719 B，SHA-256 `38137e8b79b250882402914e30f44216b773d56a52dbf670e8ac902a08fac270`，137 个文件）内含精简 workspace（`apps/launcher` + `crates/larp-archives` + `crates/larp-recommend` + `crates/larp-pccheck` + `crates/larp-game/src/settings_aliases.rs`、`settings_values.rs` + `crates/larp-core/src/xess_files.rs` + 精简根 `Cargo.toml`），已在独立 target 目录 `pkg142-target` 下 `cargo build --release` 通过。

**未验证 / 已知**：真实存档/真实游戏目录下的安装、更新、回退、旧开关恢复、存档同步、自动存档副本、磁盘清理、文件检查、基准测试与推荐设置应用全流程未在真实环境跑通（界面验证在演示沙箱完成）；上游 `cargo test` 断言英文文案，汉化后这些断言不再适用（不影响运行，未逐条适配）。

## 许可

- 上游启动器源码：GPL-3.0-or-later；本汉化修改同样 GPL-3.0-or-later。
- Noto Sans SC、Inter：SIL Open Font License 1.1。
- `assets/locales-zh.json` 中多数条目与上游 `locales/zh-CN.json`（GPL-3.0-or-later）一致，其余为本汉化翻译或更新。
