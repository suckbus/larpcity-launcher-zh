# LarpCity 启动器汉化（larpcity-launcher.exe）

给 [LarpCity](https://git.larpcity.xyz/larpcity/larp) 官方的桌面启动器 `larpcity-launcher.exe`（Rust + egui，随 **v1.4-rc.3** 首次发布）做的简体中文汉化补丁 + 源码 + 预编译 exe。

> **非官方汉化。** 与 LarpCity 作者及上游项目无关，不是官方发行版，也不包含任何游戏文件。问题请提到本仓库的 Issues，不要去上游反馈。
>
> 说明：游戏本体 **F9 性能面板 / F10 设置菜单** 的中文是上游自带的（`crates/larp-core/src/i18n.rs`，支持 `zh-CN` / `zh-TW`）：游戏内 **F10 → Language → 简体中文** 即可，或在 `Larp\user.env` 写 `LARP_LANGUAGE=zh-CN`。本仓库只汉化**启动器**这一层。

## 版本对照

| LarpCity 版本 | 启动器 | 补丁 | 说明 | 汉化版 `larpcity-launcher.exe` |
|---|---|---|---|---|
| **v1.4-rc.3** | `larpcity-launcher` 0.1.0（`apps/launcher`；Rust 1.98 + egui/eframe 0.33 + glow；首个官方启动器） | [`v1.4-rc.3/larpcity-launcher-zh-v1.4-rc.3.patch`](v1.4-rc.3/larpcity-launcher-zh-v1.4-rc.3.patch) · 31 文件 +842/−809，另加 Noto Sans SC 子集字体 | [v1.4-rc.3/NOTES.md](v1.4-rc.3/NOTES.md) | Release 附件 `larpcity-launcher-v1.4-rc.3-zh.exe` · 10,520,576 B · SHA-256 `28051ba3…46638093` |

补丁针对上游 tag `v1.4-rc.3`（提交 `5b93652c714aeb6d8fda39e1b26be3501d85e054`）的源码树。完整可编译源码在 [`v1.4-rc.3/src/`](v1.4-rc.3/src)（含字体与授权文件）。

上游发布页：<https://git.larpcity.xyz/larpcity/larp/releases/tag/v1.4-rc.3>

## 预览（v1.4-rc.3）

| 主页（深色） | 设置（浅色） |
|---|---|
| ![主页](v1.4-rc.3/preview/主页.png) | ![设置](v1.4-rc.3/preview/设置-浅色.png) |
| 版本 | 模组 · 浏览模组（浅色） |
| ![版本](v1.4-rc.3/preview/版本.png) | ![模组浏览](v1.4-rc.3/preview/模组浏览-浅色.png) |

样张由汉化版 `larpcity-launcher.exe --demo <沙箱目录> --screenshots <输出目录>` 实际渲染生成（24 个页面/尺寸/150% 缩放 × 深/浅两套共 48 张，全部人工核对）。

## 安装

**方式 A：替换官方启动器**

1. 用官方 `larp-v1.4-rc.3-windows-FULL.zip`（或对应显卡的 FULL 包）解压出 `Larp` 文件夹。
2. 备份 `Larp` 目录下的 `larpcity-launcher.exe` → `larpcity-launcher.exe.orig`。
3. 用本仓库 Release 里的 `larpcity-launcher-v1.4-rc.3-zh.exe` 覆盖 `Larp\larpcity-launcher.exe`。`bin\`、`data\`、`cache\`、`user.env`、`options.ini`、`controls.ini`、`mods\` 等都不需要动。
4. 双击运行。官方原有启动器是“完全可选”的，`series-x.cmd` / `series-s.cmd` 仍照旧可用。
5. 回滚：把 `larpcity-launcher.exe.orig` 改回 `larpcity-launcher.exe`。

**方式 B：与官方版并存（不改原文件）**

把 Release 里的 exe 复制到 `Larp` 目录并改名为 `larpcity-launcher.zh-CN.exe`，直接双击运行即可，官方原文件完全不动。

> 说明：汉化版是自编译的未签名 release 构建（与官方原生二进制同为无签名程序），首次运行 Windows 可能弹 SmartScreen 提示；上游启动器本身“永不自我替换”（更新只提示），但官方 UPDATE 包或重新解压 FULL 包会覆盖 `larpcity-launcher.exe`，届时需再次覆盖汉化版。

## 汉化了什么 / 没汉化什么

**已汉化**：首次引导 3 步（选择游戏文件夹 / 存档与缓存 / 外观）；顶栏与底栏；主页（当前游戏、版本、开始 / 停止 / 安装按钮、主机配置、统计数据、成就条、启动提示）；模组页的已安装 / 浏览模组两个标签及说明、拖放提示、脚本钩子提示；成就页；设置页全部区块（外观与辅助功能、游戏与文件夹、36 项设置项及说明 / 取值 / 默认值说明、存档备份、版本来源、Discord 动态状态、启动器更新与链接）；控制台；版本页（显卡、适用构建、版本列表、安装 / 切换 / 修复 / 回退按钮）；关于页；Ctrl+K 搜索面板与搜索索引；确认对话框；全部通知 / 错误 / 状态文案（含解压校验、下载、安装、回退、存档备份与恢复、模组、网络错误等）。

**内置模组目录**：`assets/mods-catalog.json` 的 11 个分类、39 个模组的简介、说明、依赖与许可描述已汉化；模组名称、作者名、链接保持原样。

**保留英文**：品牌名与产品名（LarpCity、LARP、NVIDIA、AMD、Intel Arc、DLSS、FSR、NGX、Streamline、MVFG、DittoSR、Xbox、PlayStation、DualSense、Discord、Ko-fi、Fluxer、Inter、Noto Sans SC 等）；`Series X` / `Series S` 型号名；配置键名、文件名、路径、命令行参数与日志原文；`--demo` / `--screenshots` 调试输出。

## 字体

汉化版在 egui 的拉丁字体（Inter）之后接入了 **Noto Sans SC** 子集（Regular / Bold 各一份，由系统自带的可变字体 `NotoSansSC-VF.ttf` 用 fontTools 在 wght=400 / 700 实例化后裁剪）：

- 字符集：ASCII、Latin-1 标点、常用标点、CJK 符号与标点、全角形式、全部 GB2312 汉字（6763 字）、箭头（含 `→` `↗`）与几何 / 符号区；
- 体积：`NotoSansSC-Regular.ttf` 2,293,736 B、`NotoSansSC-Bold.ttf` 2,292,420 B（原可变字体 17.7 MB），exe 由官方 6.06 MB 增至 10.52 MB；
- 许可：SIL Open Font License 1.1（见 `v1.4-rc.3/src/assets/fonts/OFL-NotoSansSC.txt`）。生成脚本见 `v1.4-rc.3/tools/make_fonts.py`。

## 构建方法（从源码复现）

```bash
git clone --depth 1 --branch v1.4-rc.3 https://git.larpcity.xyz/larpcity/larp.git larp-src
cd larp-src
git apply ../v1.4-rc.3/larpcity-launcher-zh-v1.4-rc.3.patch
cp -r ../v1.4-rc.3/src/assets/fonts/NotoSansSC-*.ttf apps/launcher/assets/fonts/
# 或直接使用本仓库的完整汉化源码：
#   cp -r ../v1.4-rc.3/src apps/launcher   （需与上游其余文件配套时以补丁方式打）
cd apps/launcher
cargo build --release        # Rust 1.98.1 x86_64-pc-windows-msvc，profile 为上游原样的 opt-level="s", lto="fat", strip=true, panic="abort"
```

汉化版 exe：10,520,576 字节，SHA-256 `28051ba3e379126efa23d19f60289e670f1b7f890f60c850eb86807f46638093`。

## 校验与已知限制

- 已核对官方 `BUILD.txt` 中 `larp.exe` 与 `larpcity-launcher.exe` 的 SHA-256，与发布值一致；汉化基于同一 tag 源码。
- `cargo check --release`、`cargo build --release` 通过；`--demo --screenshots` 全部 48 张界面图核对正常（中文字形、深/浅色、1024×640、1280×720、150% 缩放、键盘焦点态、消息提示）。
- **未在真实存档上跑完整的安装 / 更新 / 回退流程**（界面验证全在演示沙箱完成）。
- 本汉化是逐字面量硬编码替换，不是官方多语言功能；上游后续版本的启动器若改动界面或新增文案，需要重新适配。
- 上游源码的 `cargo test` 断言英文界面文案，汉化后这些文案断言不再适用（不影响运行）。

## 致谢与许可

- 启动器：LarpCity 项目（`apps/launcher`，GPL-3.0-or-later）。其后端沿用 Hi_Voltag3 的 launcher 设计；外观、徽标与字标由 owsware 制作。
- 字体：Inter（The Inter Project Authors，SIL OFL 1.1）；Noto Sans SC（Google / Adobe，SIL OFL 1.1）。
- 本仓库的汉化修改同样以 **GPL-3.0-or-later** 发布，见 [LICENSE](LICENSE) 与 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。
