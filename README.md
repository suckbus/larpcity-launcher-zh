# LarpCity 启动器汉化（larpcity-launcher.exe）

给 [LarpCity](https://git.larpcity.xyz/larpcity/larp) 官方桌面启动器 `larpcity-launcher.exe`（Rust + egui，自 **v1.4-rc.3** 随包发布）做的简体中文汉化补丁、源码与预编译 exe。

> **非官方汉化。** 与 LarpCity 作者及上游项目无关，不是官方发行版，也不包含任何游戏文件。问题请提到本仓库的 Issues，不要去上游反馈。
>
> 说明：游戏本体 **F9 性能面板 / F10 设置菜单 / 顶部通知** 的中文是官方引擎自带的（`locales/*.json`）：游戏内 **F10 → 显示语言（language）→ 简体中文**，或用 **F10 → 游戏语言（game language）** 单独设游戏文本/字幕；也可在 `Larp\user.env` 写 `LARP_LANGUAGE=zh-CN`。本仓库只汉化**启动器**这一层。

> 作者 B 站：[DDBirds](https://space.bilibili.com/192426856)

## 版本对照

| LarpCity 版本 | 启动器 | 补丁 | 说明 | 汉化版 `larpcity-launcher.exe` |
|---|---|---|---|---|
| **v1.4-rc.4** | `larpcity-launcher` 0.1.0（相对 rc.3 合并 379 个 PR；新增推荐设置与还原、小型显卡配置、存档导入、双 PC 存档同步、游戏文件检查、旧着色器缓存复制、四步引导（含全屏/窗口）、游戏运行时最小化、新文件夹版本切换、F10 协同设置等） | [`v1.4-rc.4/larpcity-launcher-zh-v1.4-rc.4.patch`](v1.4-rc.4/larpcity-launcher-zh-v1.4-rc.4.patch) · 52 文件 +1254/−1221，另加字体、推荐说明与授权文件 | [v1.4-rc.4/NOTES.md](v1.4-rc.4/NOTES.md) | Release 附件 `larpcity-launcher.exe` · 11,074,560 B · SHA-256 `2ae5e97b…3dfa` |
| **v1.4-rc.3**（zh.2 修复版） | `larpcity-launcher` 0.1.0（首个官方启动器：首次引导 3 步、主页、模组、成就、设置 36 项、控制台、版本、关于） | [`v1.4-rc.3/larpcity-launcher-zh-v1.4-rc.3.patch`](v1.4-rc.3/larpcity-launcher-zh-v1.4-rc.3.patch) · 31 文件 +842/−809，另加字体与授权文件 | [v1.4-rc.3/NOTES.md](v1.4-rc.3/NOTES.md) | Release 附件 `larpcity-launcher.exe` · 10,520,576 B · SHA-256 `eb36e69e…5fb813` |

补丁分别针对上游对应 tag 源码树（rc.4 `794fb7151d`，rc.3 `5b93652c7`）。完整可编译源码在 [`v1.4-rc.4/src/`](v1.4-rc.4/src) 与 [`v1.4-rc.3/src/`](v1.4-rc.3/src)。各 Release 的 exe 附件统一命名为 `larpcity-launcher.exe`，下载后可直接覆盖 `Larp\larpcity-launcher.exe`，无需改名（历史遗留的带版本后缀 exe 附件为同一构建的重复文件，忽略即可）。

> **rc.3 重要修复（zh.2）**：初版 zh.1 把设置表里作为配置**取值**的英文（`off` / `on` / `windowed` / `performance` / `classic` / `small` / `default`）误当文案翻译，写回 `user.env` / `options.ini` / `controls.ini` 的值会变成中文而导致设置不生效。zh.2 已从上游原版重建 `settings_schema.rs`，只翻显示字段，取值保持英文原值（53 组取值逐项比对一致）。**rc.3 用户请换用 zh.2 修复版**（对应 Release 的 `larpcity-launcher.exe` 附件，SHA-256 `eb36e69e…5fb813`）；rc.4 从源头采用同一做法。

上游发布页：<https://git.larpcity.xyz/larpcity/larp/releases/tag/v1.4-rc.4> · <https://git.larpcity.xyz/larpcity/larp/releases/tag/v1.4-rc.3>

## 预览（v1.4-rc.4）

| 主页（深色） | 设置 · 推荐设置（深色） |
|---|---|
| ![主页](v1.4-rc.4/preview/01-主页-深色.png) | ![设置](v1.4-rc.4/preview/02-设置-推荐设置.png) |
| 首次引导 · 全屏 / 窗口（浅色） | 存档同步 · 冲突选择（浅色） |
| ![引导](v1.4-rc.4/preview/03-引导-窗口-浅色.png) | ![存档同步](v1.4-rc.4/preview/04-存档同步-选择-浅色.png) |

v1.4-rc.3 的样张见 [`v1.4-rc.3/preview/`](v1.4-rc.3/preview/)。样张由汉化版 `larpcity-launcher.exe --demo <沙箱目录> --screenshots <输出目录>` 实际渲染生成（rc.4 为 28 个画面/尺寸/150% 缩放 × 深/浅两套共 56 张，全部人工核对）。

## 安装

以 v1.4-rc.4 为例（rc.3 同理，**版本必须对应**）：

**方式 A：替换官方启动器**

1. 用官方 `larp-v1.4-rc.4-windows-FULL.zip`（或对应显卡的 FULL 包）解压出 `Larp` 文件夹。从 rc.3 升级请先按官方说明完整覆盖到 v1.4-rc.4，不要混用 rc.3 的汉化 exe。
2. 备份 `Larp` 目录下的 `larpcity-launcher.exe` → `larpcity-launcher.exe.orig`。
3. 用本仓库 Release 里对应版本的汉化 exe（附件名就是 `larpcity-launcher.exe`，无需改名）覆盖 `Larp\larpcity-launcher.exe`。`bin\`、`data\`、`cache\`、`user.env`、`options.ini`、`controls.ini`、`mods\` 等都不需要动。
4. 双击运行。官方启动器是“完全可选”的，`series-x.cmd` / `series-s.cmd`（Linux `linux/run.sh`）照旧可用。
5. 回滚：把 `larpcity-launcher.exe.orig` 改回 `larpcity-launcher.exe`。

**方式 B：与官方版并存（不改原文件）**

把 Release 里的 exe 复制到 `Larp` 目录并改名为 `larpcity-launcher.zh-CN.exe`，直接双击即可，官方原文件完全不动。

> 汉化版是自编译的未签名 release 构建，首次运行 Windows 可能弹 SmartScreen 提示；上游启动器本身“永不自我替换”，但官方 UPDATE 包或重新解压 FULL 包会覆盖 `larpcity-launcher.exe`，届时需再次覆盖汉化版。

## 汉化了什么 / 没汉化什么

**v1.4-rc.4 已汉化**：
- 原有全部界面：顶栏/底栏、主页、模组（已安装 / 浏览模组）、成就、设置页全部区块与设置项（rc.4 共 41 项，含新增的性能面板背景/颜色、小型显卡配置、渐进式键盘油门与刹车等）、控制台、版本、关于、Ctrl+K 搜索与索引、确认框、全部通知/错误/状态文案；
- 新增功能：四步首次引导（新增全屏/窗口选择）、推荐设置页与审阅/还原对话框（含 39 条推荐理由与 `recommend.*` 建议文字）、小型显卡配置提示与引导、导入现有存档、存档同步（关闭/已同步/冲突选择/未完成恢复全部状态与对话框）、游戏文件检查、旧着色器缓存复制、新文件夹版本（启动器自带的 Larp 与在用的 Larp 不同）提示、游戏运行时最小化、F10 协同设置说明、启动诊断（慢启动/崩溃提示）、安全模式提示；
- 内置模组目录 `assets/mods-catalog.json`：11 个分类、36 个模组的简介、说明、依赖与许可描述（模组名与作者名保留原样）；
- 推荐设置说明 `assets/locales-zh.json`：39 条（16 条取自官方 `locales/zh-CN.json`，23 条由本汉化补齐）。

**保留英文**：品牌与产品名（LarpCity、LARP、NVIDIA、AMD、Intel Arc、DLSS、FSR、NGX、Streamline、MVFG、DittoSR、Xbox、PlayStation、DualSense、Discord、OneDrive、Google Drive、Dropbox、Syncthing、Ko-fi、Inter、Noto Sans SC 等）；`Series X` / `Series S`；`Windows 10` / `Windows 11`；配置键名与**取值**、文件名、路径、命令行参数、日志原文、`BUILD.txt` 匹配串；`--demo` / `--screenshots` 调试输出。

## 字体与推荐说明文件

- **字体**：在 egui 的拉丁字体（Inter）之后接入 **Noto Sans SC** 子集（Regular / Bold 各一份，由系统自带的 `NotoSansSC-VF.ttf` 用 fontTools 在 wght=400 / 700 实例化后裁剪）：ASCII、Latin-1 标点、常用标点、CJK 符号与标点、全角形式、全部 GB2312 汉字（6763 字）、箭头（`→` `↗` 等）与几何/符号区。`NotoSansSC-Regular.ttf` 2,293,736 B、`NotoSansSC-Bold.ttf` 2,292,420 B（原可变字体 17.7 MB）；许可 SIL OFL 1.1（`assets/fonts/OFL-NotoSansSC.txt`）。生成脚本见 `v1.4-rc.4/tools/make_fonts.py`。
- **推荐说明**：`v1.4-rc.4/src/assets/locales-zh.json`（`recommend.rs` 通过 `include_str!` 嵌入；`{0}` 占位符保持原样）。

## 构建方法（从源码复现）

**方式 1：补丁 + 上游仓库**（需要完整仓库以解析新依赖 `crates/larp-archives`、`crates/larp-recommend`）

```bash
git clone --depth 1 --branch v1.4-rc.4 https://git.larpcity.xyz/larpcity/larp.git larp-src
cd larp-src
git apply ../v1.4-rc.4/larpcity-launcher-zh-v1.4-rc.4.patch
# 新文件（字体 / 授权 / 推荐说明）从本仓库 v1.4-rc.4/src 复制：
cp ../v1.4-rc.4/src/assets/fonts/NotoSansSC-*.ttf apps/launcher/assets/fonts/
cp ../v1.4-rc.4/src/assets/fonts/OFL-NotoSansSC.txt apps/launcher/assets/fonts/
cp ../v1.4-rc.4/src/assets/locales-zh.json apps/launcher/assets/
cd apps/launcher
cargo build --release     # Rust 1.98.1 x86_64-pc-windows-msvc；profile 为上游原样
```

**方式 2：直接用 Release 的独立源码包 `larpcity-launcher-zh-src-v1.4-rc.4.zip`**（3,506,634 B，SHA-256 `a5740ccb9586955b1d542ce180b24b59e04f520f6532f1c68a4f36e374d4eb27`）：解压后进 `apps/launcher` 执行 `cargo build --release` 即可（内含精简 workspace 清单、`crates/larp-archives`、`crates/larp-recommend`、字体与 `locales-zh.json`，已验证独立构建通过）。

汉化版 exe（rc.4）：11,074,560 字节，SHA-256 `2ae5e97b48e7333caab153b4ea5657c67cc3129745bcb78ec0cd374c04b13dfa`。

## 校验与已知限制

- rc.4：`cargo check --release`、`cargo build --release` 通过；独立源码包在干净 target 目录构建通过；`--demo --screenshots` 全部 56 张界面图人工核对（含新引导、存档同步选择、消息提示、1024×640、150% 缩放、深/浅色）。
- rc.4 设置表已与上游逐项比对：103 组 `("value","label")` 的取值项全部一致，`LARP_*` 键名一致，`v == "default"` 等判断为英文原值；其余文件用于逻辑判断/协议/文件名的字面量均未翻译并人工复查。
- **未在真实存档/真实游戏目录上跑完整的安装、更新、回退、存档同步、文件检查与推荐设置应用流程**（界面巡检在 `--demo` 沙箱完成）。
- 硬编码汉化，不是官方多语言功能；官方后续版本改动界面或新增文案需重新适配。rc.4 的 379 个 PR 中启动器新增交互较多，若发现漏译/不通顺请提 Issue。
- 上游 `cargo test` 断言英文文案，汉化后这些断言不再适用（不影响运行）。

## 致谢与许可

- 启动器：LarpCity 项目（`apps/launcher`，GPL-3.0-or-later）。后端沿用 Hi_Voltag3 的 launcher 设计；外观、徽标与字标由 owsware 制作。
- 字体：Inter（The Inter Project Authors，SIL OFL 1.1）；Noto Sans SC（Google / Adobe，SIL OFL 1.1）。
- 本仓库汉化修改同样以 **GPL-3.0-or-later** 发布，见 [LICENSE](LICENSE) 与 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。
