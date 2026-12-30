# v1.4.1 汉化说明（NOTES）

## 上游基线

| 项目 | 值 |
|---|---|
| 项目 | LarpCity / LARP |
| 标签 | `v1.4.1`（2026-12-30 04:25 UTC 发布的 **Stable 正式版**） |
| 提交 | `52489175017a73086b7edfd1cc6780c1e249c3ff` |
| 启动器 | `apps/launcher`（独立 crate `larpcity-launcher` 0.1.0，`edition 2024`，`rust-version 1.98`） |
| 相对 v1.4.0 | 241 个合并 PR；启动器源码 37,325 行 / 83 文件 → 46,978 行 / 92 文件 |
| 新增依赖 | `anyhow`；Windows 侧扩大 `windows-sys` 特性，并新增 `windows` 0.61（大页内存权限、WinHTTP 下载、显示缩放等） |

官方 v1.4.1 启动器仍是全英文硬编码：无语言选项、无中文字符串，内嵌字体只有 Inter（Latin 子集）与 egui 自带字体，没有 CJK 字形。

> 游戏内 F9 / F10 菜单与提示的中文仍是游戏引擎官方自带的。本项目只汉化**桌面启动器**。

## 汉化做法

1. **v1.4.0 词典迁移**：以 v1.4.0 汉化工作树为一方、上游 v1.4.0 为基线、上游 v1.4.1 为新版做三方合并：上游未改的 34 个文件直接沿用 v1.4.0 汉化版；16 个文件自动合并；14 个有冲突的文件从上游 v1.4.1 原文件重建后套用 v1.4.0 译文并补译新逻辑中的文案，保留 `download.rs` 断点续传校验、`net.rs` WinHTTP 重定向、`settings_schema.rs` 新设置项等新代码。
2. **新增文案补译**：逐文件扫描生产代码中的英文字面量并对照上下文人工翻译，覆盖：
   - 新模块：`core/benchmark.rs`、`core/{driverstore,large_pages,winhttp}.rs` 及 `opened.rs`、`ui/app/{benchmark,large_pages}.rs`、`ui/window_fit.rs`；
   - 新增功能：内置 **Benchmark** 基准测试（主页按钮、运行阶段、完成/无结果/中断提示、结果卡片与复制摘要）、**大页内存**设置与授权状态提示、显卡驱动着色器存储显示与清空（NVIDIA/AMD）、电脑检查新增 **Resizable BAR** 检查、设置页新增**允许撕裂 / 景深 / 灯光阴影距离 / 纹理与模型流式加载（MiB）/ 总显存预算（MiB）**、安全模式提示更新、Streamline/MFG Unlocker 说明更新；
   - 改写后的 `ui/views/{home,onboarding,overlays,disk,verify}.rs`、`ui/app{,/disk}.rs`、`core/{download,endreason,larp,links,net,game,pccheck,recommend,startup,settings_schema}.rs` 等：主页窄屏布局与小型显卡配置提示、下载错误、崩溃/缺失着色器原因、游戏搜索提示、日志写入错误等。
3. **配置取值保护**：`settings_schema.rs` 只译显示字段；与上游 v1.4.1 逐项比对，19 个 `Kind::Choice(&[...])` 块的 76 组 `("value","label")` 首项全部一致，64 个 `LARP_*` 键名一致，`stream_budget` / `card_budget` 等小写键名一致，`default` / `ask after a crash` / `1.5` 等取值保持英文原值。
4. **推荐设置说明**：`assets/locales-zh.json` 仍为 43 条 `recommend.*`，同步 1.4.1 的两处变化：
   - `recommend.advice.small_card` 中 F10 菜单的选项卡由“内存”改为“图形”（与官方 `zh-CN.json` 更新一致）；
   - `recommend.why.tex_1` 按 1.4.1 新英文重译（官方中文未翻译该条）。
5. **保留不改**：品牌与产品名、`Series X` / `Series S`、`Windows 10` / `Windows 11`、配置键名/取值、文件名/路径、命令行参数、日志原文与日志解析前缀（如 `bench route:`、`no replacement shaders:`）、WinHTTP/Win32 符号名、注册表/XML 字段名、failpoint 名称、`--demo` / `--screenshots` 调试输出。

### 与上游源码的差异

- `git diff`（跟踪文件）：**69 个文件，+1758 / −1725 行**（`v1.4.1/larpcity-launcher-zh-v1.4.1.patch`，501,515 B）。
- 新增文件（未含在纯文本补丁中，均在 `v1.4.1/src/` 与 Release 源码包中）：
  - `apps/launcher/assets/fonts/NotoSansSC-Regular.ttf`（2,293,736 B）
  - `apps/launcher/assets/fonts/NotoSansSC-Bold.ttf`（2,292,420 B）
  - `apps/launcher/assets/fonts/OFL-NotoSansSC.txt`
  - `apps/launcher/assets/locales-zh.json`（43 条推荐设置说明）
- 代码点：`src/ui/theme.rs` 在 `install_fonts()` 把 `noto-sans-sc` / `noto-sans-sc-bold` 接到 Inter 之后（Monospace 也追加 `noto-sans-sc`）；`src/core/recommend.rs` 的 `include_str!` 指向 `assets/locales-zh.json`；`src/core/config.rs` 的 `load_own(..., "settings")` → `"设置"`、`src/core/stats.rs` 的 `"statistics"` → `"统计"`（仅用于提示文字拼接）。其余均为字符串字面量内容替换。
- 1.4.1 的 `core/gamesettings.rs` 新引入对 `crates/larp-game/src/settings_aliases.rs` 与 `settings_values.rs` 的 `include!`；独立源码包的极简 workspace 已一并附带这两个文件（不包含其余 `larp-game` 源码）。

### 字体

- 沿用 v1.4.0 的 Noto Sans SC 子集（Regular / Bold，GB2312 + 标点 + 箭头与符号区，SIL OFL 1.1），生成脚本见 `v1.4.1/tools/make_fonts.py`；1.4.1 新译文用字均在子集范围内。

## 构建与验证

环境：Windows 11，Rust 1.98.1 `x86_64-pc-windows-msvc`（`rust-toolchain.toml`）。

```
cd apps/launcher
cargo check --release      # 通过
cargo build --release      # 通过
```

产物 `target/release/larpcity-launcher.exe`：

- 大小 **11,512,832 B**
- SHA-256 `5fea5029f5de99b08b34c3171a1cf685bbf9c446802980ed4398238eb2e1fc76`

界面巡检：`--demo <空目录> --screenshots <输出目录>` 渲染 32 个画面/尺寸/缩放 × 深/浅两套共 **64 张 PNG**，逐张生成并核对：主页（含新增“基准测试”按钮）、电脑检查页（含“直接访问显卡内存 / Resizable BAR”）、首次引导、消息通知、存档同步、搜索、设置页等中文显示正常；另用临时截图项核对“显示”分区（允许撕裂、景深）、“性能”分区（灯光阴影距离、纹理与模型流式加载、总显存预算）与“游戏与文件夹”分区（文件检查新说明、磁盘空间）。

独立源码包：`larpcity-launcher-zh-src.zip`（3,732,658 B，SHA-256 `31a569a9b93197d66d71133dda964b406ab8bf3d15c4c2e39b3710b998b3a525`，132 个文件）内含精简 workspace（`apps/launcher` + `crates/larp-archives` + `crates/larp-recommend` + `crates/larp-pccheck` + `crates/larp-game/src/settings_aliases.rs`、`settings_values.rs` + 精简根 `Cargo.toml`），已在独立 target 目录 `pkg141-target` 下 `cargo build --release` 通过。

**未验证 / 已知**：真实存档/真实游戏目录下的安装、更新、回退、存档同步、自动存档副本、磁盘清理、文件检查、基准测试与推荐设置应用全流程未在真实环境跑通（界面验证在演示沙箱完成）；上游 `cargo test` 断言英文文案，汉化后 109 项断言因界面译文不匹配而失败（334 项通过），不影响构建与运行，未逐条适配。

## 许可

- 上游启动器源码：GPL-3.0-or-later；本汉化修改同样 GPL-3.0-or-later。
- Noto Sans SC、Inter：SIL Open Font License 1.1。
- `assets/locales-zh.json` 中多数条目与上游 `locales/zh-CN.json`（GPL-3.0-or-later）一致，其余为本汉化翻译或更新。
