# LarpCity 启动器汉化（larpcity-launcher.exe）

给 LarpCity 官方桌面启动器 `larpcity-launcher.exe`（Rust + egui，自 **v1.4-rc.3** 随包发布，**v1.4.0** 起为正式稳定版）做的简体中文汉化补丁、源码与预编译 exe。当前已适配 **v1.4.2**。

> **非官方汉化。** 与 LarpCity 作者及上游项目无关，不是官方发行版，也不包含任何游戏文件。问题请提到本仓库的 Issues，不要去上游反馈。
>
> 说明：游戏本体 **F9 性能面板 / F10 设置菜单 / 顶部通知** 的中文是官方引擎自带的（`locales/*.json`）：游戏内 **F10 → 显示语言（language）→ 简体中文**，或用 **F10 → 游戏语言（game language）** 单独设游戏文本/字幕；也可在 `Larp\user.env` 写 `LARP_LANGUAGE=zh-CN`。本仓库只汉化**启动器**这一层。

> 作者 B 站：[DDBirds](https://space.bilibili.com/192426856)

## 版本对照

| LarpCity 版本 | 启动器 | 补丁 | 说明 | 汉化版 `larpcity-launcher.exe` |
|---|---|---|---|---|
| **v1.4.2**（正式版） | `larpcity-launcher` 0.1.0（相对 v1.4.1 25 个提交；新增主页旧版自定义开关提示与恢复、下载分段复用、链接存档备份拦截、Benchmark 1% low 最慢帧说明、设置页 Intel XeSS 超分辨率/帧生成说明、缺失着色器改为修复/FULL 包恢复提示等） | [`v1.4.2/larpcity-launcher-zh-v1.4.2.patch`](v1.4.2/larpcity-launcher-zh-v1.4.2.patch) · 73 文件 +1807/−1776，另加字体、推荐说明与授权文件 | [v1.4.2/NOTES.md](v1.4.2/NOTES.md) | Release 附件 `larpcity-launcher.exe` · 11,608,064 B · SHA-256 `9b490468…01b7` |
| **v1.4.1**（正式版） | `larpcity-launcher` 0.1.0（相对 v1.4.0 合并 241 个 PR；新增内置 Benchmark 基准测试、大页内存设置、显卡驱动着色器缓存清空、Resizable BAR 检查、允许撕裂/景深/灯光阴影距离等设置、主页窄屏适配等） | [`v1.4.1/larpcity-launcher-zh-v1.4.1.patch`](v1.4.1/larpcity-launcher-zh-v1.4.1.patch) · 69 文件 +1758/−1725，另加字体、推荐说明与授权文件 | [v1.4.1/NOTES.md](v1.4.1/NOTES.md) | Release 附件 `larpcity-launcher.exe` · 11,512,832 B · SHA-256 `5fea5029…fc76` |
| **v1.4.0**（正式版） | `larpcity-launcher` 0.1.0（相对 rc.4 合并 156 个 PR；新增电脑检查页与首次引导电脑检查步骤、自动存档副本、磁盘空间与旧着色器清理、NVIDIA 着色器堆状态与设置命令、自定义设置文件入口、游戏失败原因说明、16:10 分辨率等） | [`v1.4.0/larpcity-launcher-zh-v1.4.0.patch`](v1.4.0/larpcity-launcher-zh-v1.4.0.patch) · 64 文件 +1516/−1483，另加字体、推荐说明与授权文件 | [v1.4.0/NOTES.md](v1.4.0/NOTES.md) | Release 附件 `larpcity-launcher.exe` · 11,271,168 B · SHA-256 `e99b0f91…3e25` |
| **v1.4-rc.4** | `larpcity-launcher` 0.1.0（相对 rc.3 合并 379 个 PR；新增推荐设置与还原、小型显卡配置、存档导入、双 PC 存档同步、游戏文件检查、旧着色器缓存复制、四步引导（含全屏/窗口）、游戏运行时最小化、新文件夹版本切换、F10 协同设置等） | [`v1.4-rc.4/larpcity-launcher-zh-v1.4-rc.4.patch`](v1.4-rc.4/larpcity-launcher-zh-v1.4-rc.4.patch) · 52 文件 +1254/−1221，另加字体、推荐说明与授权文件 | [v1.4-rc.4/NOTES.md](v1.4-rc.4/NOTES.md) | Release 附件 `larpcity-launcher.exe` · 11,074,560 B · SHA-256 `2ae5e97b…3dfa` |
| **v1.4-rc.3**（zh.2 修复版） | `larpcity-launcher` 0.1.0（首个官方启动器：首次引导 3 步、主页、模组、成就、设置 36 项、控制台、版本、关于） | [`v1.4-rc.3/larpcity-launcher-zh-v1.4-rc.3.patch`](v1.4-rc.3/larpcity-launcher-zh-v1.4-rc.3.patch) · 31 文件 +842/−809，另加字体与授权文件 | [v1.4-rc.3/NOTES.md](v1.4-rc.3/NOTES.md) | Release 附件 `larpcity-launcher.exe` · 10,520,576 B · SHA-256 `eb36e69e…5fb813` |

补丁分别针对上游对应 tag 源码树（v1.4.2 `989b834956`，v1.4.1 `5248917501`，v1.4.0 `ebb48959a3`，rc.4 `794fb7151d`，rc.3 `5b93652c7`）。完整可编译源码在 [`v1.4.2/src/`](v1.4.2/src)、[`v1.4.1/src/`](v1.4.1/src)、[`v1.4.0/src/`](v1.4.0/src)、[`v1.4-rc.4/src/`](v1.4-rc.4/src) 与 [`v1.4-rc.3/src/`](v1.4-rc.3/src)。各 Release 的 exe 附件统一命名为 `larpcity-launcher.exe`，下载后可直接覆盖 `Larp\larpcity-launcher.exe`，无需改名。

> **rc.3 重要修复（zh.2）**：初版 zh.1 把设置表里作为配置**取值**的英文（`off` / `on` / `windowed` / `performance` / `classic` / `small` / `default`）误当文案翻译，写回 `user.env` / `options.ini` / `controls.ini` 的值会变成中文而导致设置不生效。zh.2 已从上游原版重建 `settings_schema.rs`，只翻显示字段，取值保持英文原值（53 组取值逐项比对一致）。**rc.3 用户请换用 zh.2 修复版**（对应 Release 的 `larpcity-launcher.exe` 附件，SHA-256 `eb36e69e…5fb813`）；rc.4 与 v1.4.0 从源头采用同一做法。

## 预览（v1.4.2）

| 主页（深色） | 首次引导 · 电脑检查（浅色） |
|---|---|
| ![主页](v1.4.2/preview/01-主页-深色.png) | ![引导](v1.4.2/preview/02-引导-电脑检查-浅色.png) |
| 电脑检查页（深色） | 设置 · 推荐设置（深色） |
| ![电脑检查](v1.4.2/preview/03-电脑检查-深色.png) | ![设置](v1.4.2/preview/04-设置-推荐设置-深色.png) |

v1.4.1 的样张见 [`v1.4.1/preview/`](v1.4.1/preview/)，v1.4.0 见 [`v1.4.0/preview/`](v1.4.0/preview/)，v1.4-rc.4 见 [`v1.4-rc.4/preview/`](v1.4-rc.4/preview/)，rc.3 见 [`v1.4-rc.3/preview/`](v1.4-rc.3/preview/)。样张由汉化版 `larpcity-launcher.exe --demo <沙箱目录> --screenshots <输出目录>` 实际渲染生成（v1.4.2 为 32 个画面/尺寸/150% 缩放 × 深/浅两套共 64 张，全部核对）。

## 安装

以 v1.4.2 为例（v1.4.1、v1.4.0、rc.4、rc.3 同理，**版本必须对应**）：

**方式 A：替换官方启动器**

1. 用官方 `larp-v1.4.2-windows-FULL.zip`（NVIDIA；AMD 为 `larp-v1.4.2-amd-windows-amd-FULL.zip`，或对应显卡的 FULL 包）解压出 `Larp` 文件夹。v1.4.2 起一个 FULL 包同时用于全新安装和更新，关闭游戏与启动器后解压到包含 `Larp` 的文件夹并覆盖即可。不要混用旧版汉化 exe。
2. 备份 `Larp` 目录下的 `larpcity-launcher.exe` → `larpcity-launcher.exe.orig`。
3. 用本仓库 Release 里对应版本的汉化 exe（附件名就是 `larpcity-launcher.exe`，无需改名）覆盖 `Larp\larpcity-launcher.exe`。`bin\`、`data\`、`cache\`、`user.env`、`options.ini`、`controls.ini`、`mods\` 等都不需要动。
4. 双击运行。官方启动器是“完全可选”的，`series-x.cmd` / `series-s.cmd`（Linux `linux/run.sh`）照旧可用。
5. 回滚：把 `larpcity-launcher.exe.orig` 改回 `larpcity-launcher.exe`。

**方式 B：与官方版并存（不改原文件）**

把 Release 里的 exe 复制到 `Larp` 目录并改名为 `larpcity-launcher.zh-CN.exe`，直接双击即可，官方原文件完全不动。

> 汉化版是自编译的未签名 release 构建，首次运行 Windows 可能弹 SmartScreen 提示；上游启动器本身“永不自我替换”，但官方 UPDATE 包或重新解压 FULL 包会覆盖 `larpcity-launcher.exe`，届时需再次覆盖汉化版。

## 汉化了什么 / 没汉化什么

**v1.4.2 已汉化**：
- 原有全部界面与提示：顶栏/底栏、主页、模组（已安装 / 浏览模组）、成就、设置页全部区块与设置项、控制台、版本、关于、Ctrl+K 搜索与索引、确认框、全部通知/错误/状态文案；
- v1.4.2 新增：**主页旧版自定义开关提示**（显示/隐藏列表、不带这些设置启动、恢复它们、保持略过、备份副本手动处理提示）、**Benchmark 1% low 最慢帧说明**与结果卡片标签、设置页新增 **Intel XeSS 超分辨率 / XeSS 帧生成**说明、缺失 `shader-replace` 改为“版本 → 修复 / FULL 包恢复”提示、链接存档备份拦截与备份前检查提示、游戏运行时安装恢复/首次设置写入/操控更改提示、下载取消提示；
- v1.4.1 新增：**内置 Benchmark 基准测试**（主页“基准测试”按钮、运行阶段、完成/无结果/中断提示、结果卡片与复制摘要）、**大页内存**设置与权限状态提示、**显卡驱动着色器存储**显示与清空（NVIDIA/AMD）、电脑检查新增 **Resizable BAR** 检查、新设置项（允许撕裂、景深、灯光阴影距离、纹理与模型流式加载（MiB）、总显存预算（MiB））及安全模式/Streamline/MFG Unlocker 说明更新、主页窄屏布局与小型显卡配置提示；
- v1.4.0 新增功能：**电脑检查页**（内存余量、页面文件、内存容量与频率、显卡/驱动、NVIDIA 着色器堆与着色器缓存、游戏所在磁盘、Windows 版本、电源计划）、**五步首次引导**（新增第 3 步电脑检查与推荐设置）、主页提示与开始游戏前的危险检查确认框、**自动存档副本**（启动前/关闭后自动复制、保留最近 10 份、可“保留”为手动备份）、**磁盘空间**统计与旧驱动/旧版本残留着色器清理、**NVIDIA 着色器堆**状态与复制设置命令、**自定义设置文件**入口、**游戏失败原因说明**（退出码/信号/日志原因）与“收集日志”按钮、节能模式警告、16:10 分辨率选项（2880×1800 / 2560×1600 / 1920×1200 / 1280×800）、性能面板“大/详细”档；
- 内置模组目录 `assets/mods-catalog.json`：11 个分类、36 个模组的简介、说明、依赖与许可描述（模组名与作者名保留原样）；
- 推荐设置说明 `assets/locales-zh.json`：43 条 `recommend.*`（v1.4.2 未改动键，沿用 1.4.1 对 `advice.small_card` 的“图形”选项卡更新与 `why.tex_1` 重译）。

**保留英文**：品牌与产品名（LarpCity、LARP、NVIDIA、AMD、Intel Arc、DLSS、FSR、NGX、Streamline、MVFG、DittoSR、Xbox、PlayStation、DualSense、Discord、OneDrive、Google Drive、Dropbox、Nextcloud、Syncthing、Ko-fi、Inter、Noto Sans SC 等）；`Series X` / `Series S`；`Windows 10` / `Windows 11`；配置键名与**取值**、文件名、路径、命令行参数、日志原文、`BUILD.txt` 匹配串；`--demo` / `--screenshots` 调试输出。

## 字体与推荐说明文件

- **字体**：在 egui 的拉丁字体（Inter）之后接入 **Noto Sans SC** 子集（Regular / Bold 各一份，由系统自带的 `NotoSansSC-VF.ttf` 用 fontTools 在 wght=400 / 700 实例化后裁剪）：ASCII、Latin-1 标点、常用标点、CJK 符号与标点、全角形式、全部 GB2312 汉字（6763 字）、箭头（`→` `↗` 等）与几何/符号区。`NotoSansSC-Regular.ttf` 2,293,736 B、`NotoSansSC-Bold.ttf` 2,292,420 B（原可变字体 17.7 MB）；许可 SIL OFL 1.1（`assets/fonts/OFL-NotoSansSC.txt`）。生成脚本见 `v1.4.2/tools/make_fonts.py`。
- **推荐说明**：`v1.4.2/src/assets/locales-zh.json`（`recommend.rs` 通过 `include_str!` 嵌入；`{0}` 占位符保持原样）。

## 构建方法（从源码复现）

> 本仓库不提供上游仓库链接，请通过上游官方渠道获取对应 tag（`v1.4.2`）源码树。

**方式 1：补丁 + 上游源码**（需要完整上游源码树以解析 `crates/larp-archives`、`crates/larp-recommend`、`crates/larp-pccheck`，以及 `crates/larp-game` 与 `crates/larp-core/src/xess_files.rs` 的 `include!` / `#[path]` 文件）

```bash
# 将 <LarpCity 源码仓库地址> 替换为你自备的上游源码仓库地址
git clone --depth 1 --branch v1.4.2 <LarpCity 源码仓库地址> larp-src
cd larp-src
git apply ../v1.4.2/larpcity-launcher-zh-v1.4.2.patch
# 新文件（字体 / 授权 / 推荐说明）从本仓库 v1.4.2/src 复制：
cp ../v1.4.2/src/assets/fonts/NotoSansSC-*.ttf apps/launcher/assets/fonts/
cp ../v1.4.2/src/assets/fonts/OFL-NotoSansSC.txt apps/launcher/assets/fonts/
cp ../v1.4.2/src/assets/locales-zh.json apps/launcher/assets/
cd apps/launcher
cargo build --release     # Rust 1.98.1 x86_64-pc-windows-msvc；profile 为上游原样
```

**方式 2：直接用 Release 的独立源码包 `larpcity-launcher-zh-src.zip`**（3,775,719 B，SHA-256 `38137e8b79b250882402914e30f44216b773d56a52dbf670e8ac902a08fac270`）：解压后进 `apps/launcher` 执行 `cargo build --release` 即可（内含精简 workspace、`crates/larp-archives`、`crates/larp-recommend`、`crates/larp-pccheck`、`crates/larp-game/src/settings_aliases.rs` 与 `settings_values.rs`、`crates/larp-core/src/xess_files.rs`、字体与 `locales-zh.json`，已验证独立构建通过）。

汉化版 exe（v1.4.2）：11,608,064 字节，SHA-256 `9b49046887385aecc68b733d6437c11c0a7133b9f3514507d8ad7843c2aa01b7`。

## 校验与已知限制

- v1.4.2：`cargo build --release` 通过；独立源码包在干净 target 目录构建通过；`--demo --screenshots` 全部 64 张界面图生成并核对（含新增 XeSS 设置说明、1024×640、150% 缩放、深/浅色）。
- v1.4.2 设置表已与上游逐项比对：19 个选项块的 78 组 `("value","label")` 取值与上游一致，64 个 `LARP_*` 键名一致，`default` / `ask after a crash` / `xess` 等判断保持英文原值；`gamesettings::NEW_FILE` 文件识别标记保持英文原文；其余文件用于逻辑判断/协议/文件名的字面量均未翻译并人工复查。
- 上游 `cargo test` 断言英文文案，汉化后这些断言不再适用（不影响构建与运行，未逐条适配）。
- **未在真实存档/真实游戏目录上跑完整的安装、更新、回退、旧开关恢复、存档同步、文件检查、自动存档副本、磁盘清理、基准测试与推荐设置应用流程**（界面巡检在 `--demo` 沙箱完成）。
- 硬编码汉化，不是官方多语言功能；官方后续版本改动界面或新增文案需重新适配。v1.4.2 的 25 个提交中启动器新增内容较多，若发现漏译/不通顺请提 Issue。

## 致谢与许可

- **致谢**：感谢 LarpCity 项目及贡献者开源的官方启动器；启动器后端沿用 Hi_Voltag3 的 launcher 设计，外观、徽标与字标由 owsware 制作。
- 启动器：LarpCity 项目（`apps/launcher`，GPL-3.0-or-later）。
- 字体：Inter（The Inter Project Authors，SIL OFL 1.1）；Noto Sans SC（Google / Adobe，SIL OFL 1.1）。
- 本仓库汉化修改同样以 **GPL-3.0-or-later** 发布，见 [LICENSE](LICENSE) 与 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。