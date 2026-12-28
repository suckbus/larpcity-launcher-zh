# v1.4.0 汉化说明（NOTES）

## 上游基线

| 项目 | 值 |
|---|---|
| 项目 | LarpCity / LARP |
| 标签 | `v1.4.0`（2026-12-27 发布的 **Stable 正式版**） |
| 提交 | `ebb48959a3fd4e74c106b553cb2f05758caab261` |
| 启动器 | `apps/launcher`（独立 crate `larpcity-launcher` 0.1.0，`edition 2024`，`rust-version 1.98`） |
| 相对 rc.4 | 156 个合并 PR；启动器源码 31,478 行 / 65 文件 → 37,325 行 / 83 文件 |
| 新增依赖 | `larp-pccheck`（同仓库 `crates/`，仅依赖 Windows 声明，用于读取内存/页面文件/磁盘信息） |

官方 v1.4.0 启动器仍是全英文硬编码：无语言选项、无中文字符串，内嵌字体只有 Inter（Latin 子集）与 egui 自带字体，没有 CJK 字形。

> 游戏内 F9 / F10 菜单与提示的中文仍是游戏引擎官方自带的。本项目只汉化**桌面启动器**。

## 汉化做法

1. **rc.4 词典迁移**：以 rc.4 汉化工作树为一方、上游 rc.4 为基线、上游 v1.4.0 为新版做三方合并：上游未改的 29 个文件直接沿用 rc.4 汉化版；13 个有改动的文件自动合并；10 个有冲突的文件逐块人工合并，改为只翻显示文案、保留新逻辑。
2. **新增文案补译**：逐文件扫描生产代码中的英文字面量并对照上下文人工翻译，覆盖：
   - 新模块：`core/{disk,endreason,pccheck,preflight,savecopies,shaderheap}.rs`、`ui/app/{copies,disk,own_settings,pc_checks,setup,shader_heap}.rs`、`ui/views/{disk,pc_checks}.rs`；
   - 改写后的 `ui/views/{home,onboarding,overlays,recommend,settings}.rs`、`ui/app{,/recommend,/sync}.rs`、`core/{carry,links,recommend,savesync,settings_schema}.rs` 等；
   - 新增界面：电脑检查页、五步首次引导第 3 步（电脑检查与推荐设置）、主页提示与开始游戏前确认框、自动存档副本与“保留”、磁盘空间统计与旧着色器清理、NVIDIA 着色器堆状态与命令、自定义设置文件入口、游戏失败原因与日志收集按钮、节能模式警告等。
3. **配置取值保护**：`settings_schema.rs` 只译显示字段；与上游 v1.4.0 逐项比对，全部 `("value","label")` 取值的 value 一致、`LARP_*` 键名一致、`v == "default"` 判断保持英文原值。1.4.0 新增的 `2880x1800` / `2560x1600` / `1920x1200` / `1280x800` 16:10 分辨率及性能面板 `full` 档仅翻译显示名（`大`）。
4. **推荐设置说明**：`assets/locales-zh.json` 更新至 1.4.0 的 43 条 `recommend.*`：
   - 21 条与上游 `locales/zh-CN.json` 一致（其中 `recommend.advice.amd_menus`、`recommend.why.card_default`、`recommend.advice.small_card` 同步 1.4.0 的新中文）；
   - 新增 `recommend.why.fg_2x_8gb`（官方中文缺失，本汉化补齐）、`recommend.why.fg_off_small`、`recommend.why.mode_performance`、`recommend.why.tex_bias_default`；
   - 其余沿用 rc.4 本汉化译文。
5. **保留不改**：品牌与产品名、`Series X` / `Series S`、`Windows 10` / `Windows 11`、配置键名/取值、文件名/路径、命令行参数、日志原文、注册表/XML 字段名、failpoint 名称、`--demo` / `--screenshots` 调试输出。

### 与上游源码的差异

- `git diff`（跟踪文件）：**64 个文件，+1516 / −1483 行**（`v1.4.0/larpcity-launcher-zh-v1.4.0.patch`）。
- 新增文件（未含在纯文本补丁中，均在 `v1.4.0/src/` 与 Release 源码包中）：
  - `apps/launcher/assets/fonts/NotoSansSC-Regular.ttf`（2,293,736 B）
  - `apps/launcher/assets/fonts/NotoSansSC-Bold.ttf`（2,292,420 B）
  - `apps/launcher/assets/fonts/OFL-NotoSansSC.txt`
  - `apps/launcher/assets/locales-zh.json`（43 条推荐设置说明）
- 代码点：`src/ui/theme.rs` 在 `install_fonts()` 把 `noto-sans-sc` / `noto-sans-sc-bold` 接到 Inter 之后（Monospace 也追加 `noto-sans-sc`）；`src/core/recommend.rs` 的 `include_str!` 指向 `assets/locales-zh.json`；`src/core/config.rs` 的 `load_own(..., "settings")` → `"设置"`、`src/core/stats.rs` 的 `"statistics"` → `"统计"`（仅用于提示文字拼接）。其余均为字符串字面量内容替换。

### 字体

- 沿用 rc.4 的 Noto Sans SC 子集（Regular / Bold，GB2312 + 标点 + 箭头与符号区，SIL OFL 1.1），生成脚本见 `v1.4.0/tools/make_fonts.py`；1.4.0 新译文用字均在子集范围内。

## 构建与验证

环境：Windows 11，Rust 1.98.1 `x86_64-pc-windows-msvc`（`rust-toolchain.toml`）。

```
cd apps/launcher
cargo check --release      # 通过
cargo build --release      # 通过
```

产物 `target/release/larpcity-launcher.exe`：

- 大小 **11,271,168 B**
- SHA-256 `e99b0f91d35f4167a1769373e4aebe5eaa76a0cbb56daf134991577dde473e25`

界面巡检：`--demo <空目录> --screenshots <输出目录>` 渲染 32 个画面/尺寸/缩放 × 深/浅两套共 **64 张 PNG**，逐张核对：中文无缺字方块、无截断遮挡、深浅色与 1024×640 / 150% 缩放正常；另用临时截图项核对设置页“磁盘空间”各分项与“自动存档副本”行。已检查：电脑检查页、首次引导电脑检查步骤、主页提示、消息通知、存档同步、搜索、设置页。

独立源码包：`larpcity-launcher-zh-src.zip`（3,607,939 B，SHA-256 `1dc64b23c6646ab225c392f2d55727e62c02817dbb000dbe639f87db6962ea43`）内含精简 workspace（`apps/launcher` + `crates/larp-archives` + `crates/larp-recommend` + `crates/larp-pccheck` + 精简根 `Cargo.toml`），已在独立 target 目录下 `cargo build --release` 通过。

**未验证**：真实存档/真实游戏目录下的安装、更新、回退、存档同步、自动存档副本、磁盘清理、文件检查与推荐设置应用全流程；上游 `cargo test` 断言英文文案，汉化后这些断言不再适用（未逐条适配）。

## 许可

- 上游启动器源码：GPL-3.0-or-later；本汉化修改同样 GPL-3.0-or-later。
- Noto Sans SC、Inter：SIL Open Font License 1.1。
- `assets/locales-zh.json` 中 21 条与上游 `locales/zh-CN.json`（GPL-3.0-or-later）一致，其余 22 条为本汉化翻译。