# v1.4-rc.4 汉化说明（NOTES）

## 上游基线

| 项目 | 值 |
|---|---|
| 项目 | LarpCity / LARP |
| 标签 | `v1.4-rc.4`（2026-12-25 发布，[Test] 预发布测试版） |
| 提交 | `794fb7151d08cc192cee9cf484ca7f388ecf7731` |
| 启动器 | `apps/launcher`（独立 crate `larpcity-launcher` 0.1.0，`edition 2024`，`rust-version 1.98`） |
| 相对 rc.3 | 379 个合并 PR；启动器源码 15,902 → 31,478 行，`apps/launcher` 63 文件 +18,081/−535 行 |
| 新增依赖 | `larp-archives`、`larp-recommend`（同仓库 `crates/`，均无外部依赖）；`larp-recommend` 的说明文字来自 `locales/` |

官方 rc.4 启动器仍是全英文硬编码：无语言选项、无中文字符串，内嵌字体只有 Inter（Latin 子集）与 egui 自带的 Ubuntu-Light / NotoEmoji / emoji-icon-font / Hack，没有 CJK 字形。

> 游戏内 F9 / F10 菜单与提示的中文仍是游戏引擎官方自带的（`locales/zh-CN.json` 等）。rc.4 的 F10 菜单把“显示语言（language）”与“游戏语言（game language，改游戏文本/字幕）”分开；本项目只汉化**桌面启动器**。

## 汉化做法

1. **旧词典迁移**：把 rc.3 的 29 个文件词典（约 730 处字面量）套到 rc.4 对应文件上；rc.4 中仍保留的原文案自动沿用。
2. **新增文案补译**：逐文件提取 rc.4 生产代码中的新增英文字面量，按上下文人工翻译（约 400 余处），覆盖全部新增界面与提示：
   - 新模块：`ui/app/{carry,own_folder,recommend,sync,unfinished,verify}.rs`、`ui/views/{carry,own_folder,recommend,verify}.rs`、`core/{carry,gamesettings,own_folder,recommend,replaced,safemode,savesync*,startup}.rs` 等；
   - 原有文件的新文案：`ui/app.rs`、`ui/views/{home,onboarding,overlays,settings}.rs`、`core/{larp,saves,game,gpu,achievements,settings_schema,...}.rs`；
   - 首次引导 4 步（含全屏/窗口）、推荐设置、小型显卡配置、存档导入、存档同步、游戏文件检查、旧着色器缓存复制、新文件夹版本、启动诊断与安全模式等全部新界面。
3. **配置取值修复**：rc.3 的词典把 `settings_schema.rs` 中作为配置**取值**的英文（`off` / `on` / `windowed` / `performance` / `classic` / `small` / `default`）也当显示文案翻译了（例如 `stream_budget` 校验的 `v == "default"` 被改成中文），导致写入 `user.env` / `options.ini` / `controls.ini` 的值变成中文。rc.4 从上游原版 `settings_schema.rs` 重新出发，仅翻译显示字段：
   - 已逐项比对：官方 103 组 `("value","label")` 的第一项（取值）完全一致；`LARP_*` 常量 109 个完全一致；`v == "default"` 保持原样；
   - 其余文件中用于逻辑判断/协议/文件名的字面量（环境变量名、`HTTP 416`、`LARP_GPU::host:` 日志解析前缀、failpoint 名称、`xinput1_4.dll`、`LarpCity saves` 同步目录名、`BUILD.txt` 的 `Windows NVIDIA` 等）全部保留英文。
4. **推荐设置说明**：`core/recommend.rs` 的 `text()` 原先编译期嵌入 `locales/en.json` 的 `recommend.*` 文本（39 条）。新增 `assets/locales-zh.json`：
   - 16 条直接采用官方 `locales/zh-CN.json` 的既有中文；
   - 其余 23 条（12 条 `recommend.advice.*` + 10 条 `recommend.why.*` 等）由本汉化补齐为中文（`{0}` 占位符保持原样）；
   - `recommend.rs` 的 `include_str!` 改指向 `../../assets/locales-zh.json`（同时解决源码包独立构建缺少仓库根 `locales/` 的问题）。
5. **保留不改**：品牌与产品名（LarpCity、LARP、NVIDIA、AMD、Intel Arc、DLSS、FSR、NGX、Streamline、MVFG、DittoSR、Xbox、PlayStation、DualSense、Discord、OneDrive、Google Drive、Dropbox、Syncthing、Ko-fi、Inter 等）、`Series X` / `Series S`、`Windows 10` / `Windows 11`、配置键名/取值、文件名/路径、命令行参数、`--demo` / `--screenshots` 调试输出。

### 与上游源码的差异

- `git diff`（跟踪文件）：**52 个文件，+1254 / −1221 行**（`v1.4-rc.4/larpcity-launcher-zh-v1.4-rc.4.patch`）。
- 新增文件（未含在纯文本补丁中，均在 `v1.4-rc.4/src/` 与 Release 源码包中）：
  - `apps/launcher/assets/fonts/NotoSansSC-Regular.ttf`（2,293,736 B）
  - `apps/launcher/assets/fonts/NotoSansSC-Bold.ttf`（2,292,420 B）
  - `apps/launcher/assets/fonts/OFL-NotoSansSC.txt`
  - `apps/launcher/assets/locales-zh.json`（39 条推荐设置说明）
- 代码点：`src/ui/theme.rs` 在 `install_fonts()` 把 `noto-sans-sc` / `noto-sans-sc-bold` 接到 Inter 之后（Monospace 也追加 `noto-sans-sc`）；`src/core/recommend.rs` 的 `include_str!` 指向 `assets/locales-zh.json`；`src/core/config.rs` 的 `load_own(..., "settings")` → `"设置"`、`src/core/stats.rs` 的 `"statistics"` → `"统计"`（仅用于提示文字拼接）。其余均为字符串字面量内容替换。
- `assets/mods-catalog.json` 与 rc.3 内容一致（11 分类 / 36 个模组；仅译文不同）。

### 字体

- 来源：本机 `C:\Windows\Fonts\NotoSansSC-VF.ttf`（Noto Sans SC 可变字体 17.7 MB，SIL OFL 1.1），`fontTools` 实例化 `wght=400` / `700` 后子集化；
- 字符集：ASCII、Latin-1 标点、常用标点、CJK 符号与标点、全角形式、箭头（U+2190–21FF）、几何/符号（U+25A0–27BF）、全部 GB2312 汉字（6763 字）；
- 生成脚本：`v1.4-rc.4/tools/make_fonts.py`；新增译文用字已全量校验落在字体 cmap 内（仅 emoji 图标与西里尔测试路径走 egui 自带回退）。

## 构建与验证

环境：Windows 11，Rust 1.98.1 `x86_64-pc-windows-msvc`（`rust-toolchain.toml`），VS 2022 Build Tools。

```
cd apps/launcher
cargo check --release      # 通过
cargo build --release      # 通过
```

产物 `target/release/larpcity-launcher.exe`：

- 大小 **11,074,560 B**
- SHA-256 `2ae5e97b48e7333caab153b4ea5657c67cc3129745bcb78ec0cd374c04b13dfa`

界面巡检：`--demo <空目录> --screenshots <输出目录>` 渲染 28 个画面/尺寸/缩放 × 深/浅两套共 **56 张 PNG**（新增引导第 3 步“窗口/全屏”、存档同步关闭/已同步/冲突选择等），逐张核对：中文无缺字方块、无截断遮挡、深浅色与 1024×640 / 150% 缩放正常；存档同步选择对话框与消息提示均已中文。`--screenshots` 演示夹具里游戏打印的英文（示例游戏标题、演示脚本输出）保留原样，不属于启动器界面文案。

独立源码包：`larpcity-launcher-zh-src-v1.4-rc.4.zip`（3,506,634 B，SHA-256 `a5740ccb9586955b1d542ce180b24b59e04f520f6532f1c68a4f36e374d4eb27`）内含精简 workspace（`apps/launcher` + `crates/larp-archives` + `crates/larp-recommend` + 精简 `Cargo.toml`），已在干净 target 目录下 `cargo build --release` 通过，产物与发布 exe 同尺寸。

**未验证**：真实存档/真实游戏目录下的安装、更新、回退、存档同步、文件检查与推荐设置应用全流程（界面巡检在 `--demo` 沙箱完成）；上游 `cargo test` 断言英文文案，汉化后这些文案断言不再适用（未逐条适配）。

## 许可

- 上游启动器源码：GPL-3.0-or-later；本汉化修改同样 GPL-3.0-or-later。
- Noto Sans SC、Inter：SIL Open Font License 1.1。
- `assets/locales-zh.json` 中 16 条来自上游 `locales/zh-CN.json`（GPL-3.0-or-later），其余 23 条为本汉化翻译。
- 致谢：LarpCity 项目及贡献者；Hi_Voltag3（launcher 设计）；owsware（外观、徽标与字标）。
