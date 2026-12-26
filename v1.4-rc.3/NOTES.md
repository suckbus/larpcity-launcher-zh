# v1.4-rc.3 汉化说明（NOTES）

## 上游基线

| 项目 | 值 |
|---|---|
| 项目 | LarpCity / LARP |
| 标签 | `v1.4-rc.3` |
| 提交 | `5b93652c714aeb6d8fda39e1b26be3501d85e054` |
| 启动器 | `apps/launcher`（独立 crate `larpcity-launcher` 0.1.0，`edition 2024`，`rust-version 1.98`） |
| 语言 / 依赖 | Rust 1.98.1（x86_64-pc-windows-msvc）；`eframe 0.33`（egui + glow + accesskit）、`ureq`、`sha2`、`zip`、`rfd`、`winreg` |

官方 v1.4-rc.3 启动器（`larpcity-launcher.exe`，6,064,128 B）界面为全英文硬编码：没有语言选项、没有任何中文字符串，内嵌字体只有 Inter（Latin 子集）、Ubuntu-Light、NotoEmoji、emoji-icon-font、Hack，不含 CJK 字形。因此只替换文字会显示方块，需要同时嵌入中文字体。

上游 v1.4-rc.3 的 `BUILD.txt` 记录 `larp.exe` 与 `larpcity-launcher.exe` 的 SHA-256，本仓库构建前已与官方包逐个核对一致。

## 汉化做法

1. **逐字面量替换**：用能识别 Rust 词法的替换脚本（跳过注释、字符字面量 `'"'`、raw string），只改 `src/**/*.rs` 与 `assets/mods-catalog.json` 中普通字符串字面量的内容，不改代码逻辑。格式占位符（`{}`、`{e}`、`{name}`、`{:.0}` 等）全部保留，`cargo check` 的 `format!` 编译期检查通过。
2. **数量**：约 680 处文案（含重复出现的同一字面量），覆盖 `ui/` 全部 8 个界面文件、`core/` 13 个含用户可见信息的模块（`settings_schema`、`install`、`saves`、`mods`、`releases`、`net`、`download`、`ziputil`、`game`、`gpu`、`config`、`links`、`logs`、`stats`、`sysinfo`、`update`、`discord`、`inifile`、`achievements`、`timefmt`、`larp`）；另汉化 `assets/mods-catalog.json` 的 11 个分类、39 个模组的简介 / 说明 / 依赖 / 许可描述。
3. **保留不改**：用于逻辑判断的字符串（环境变量名、配置键、`HTTP 416`、`larp_gpu::host:` 等日志解析前缀、`failpoint` 名称、`xinput1_4.dll`、`backup.txt` / `rollover` 文件名等）、品牌与产品名、`Series X` / `Series S`、模组名称与作者名、`--demo` / `--screenshots` 调试输出。

### 与上游源码的差异

- `git diff`：31 个文件改动，+842 / −809 行（`v1.4-rc.3/larpcity-launcher-zh-v1.4-rc.3.patch`）。
- 新增文件：`apps/launcher/assets/fonts/NotoSansSC-Regular.ttf`（2,293,736 B）、`NotoSansSC-Bold.ttf`（2,292,420 B）、`OFL-NotoSansSC.txt`（Noto Sans SC 的 OFL 1.1 授权与裁剪说明）。
- 主要代码点：`src/ui/theme.rs` 在 `install_fonts()` 中为 Proportional / semibold / bold 三个 family 在 Inter 之后插入 `noto-sans-sc` / `noto-sans-sc-bold` 回退，并给 Monospace 追加 `noto-sans-sc`（用于控制台里的中文注释/路径）。其余均为文案。
- `src/core/config.rs` 的 `load_own(..., "settings")` 改为 `"设置"`，`src/core/stats.rs` 的 `"statistics"` 改为 `"统计"`，使“配置文件无法读取”的提示拼成通顺中文。

### 字体

- 来源：本机系统自带的 `C:\Windows\Fonts\NotoSansSC-VF.ttf`（Noto Sans SC 可变字体，17.7 MB，SIL OFL 1.1，© 2014-2021 Adobe，Reserved Font Name 'Source'）。
- 处理：`fontTools.varLib.instancer` 实例化 `wght=400` 与 `wght=700`；`fontTools.subset` 裁剪到 ASCII、Latin-1、常用标点（U+2000–206F）、CJK 符号（U+3000–303F）、全角形式（U+FF00–FFEF）、箭头（U+2190–21FF）、几何图形与符号（U+25A0–27BF）、全部 GB2312 汉字（6763 字），保留 `*` layout features。
- 生成脚本：`v1.4-rc.3/tools/make_fonts.py`（默认读 `C:\Windows\Fonts\NotoSansSC-VF.ttf`，输出到 `../src/assets/fonts/`）。
- 未覆盖字符（Cyrillic 测试路径、`→` 以外的 emoji 图标等）继续走 egui 自带字体回退；界面里用到的 `ℹ ✔ ⚠ ⚙ 🔌 🏠` 等符号与改造前一致。

## 构建与验证

环境：Windows 11、Rust 1.98.1 `x86_64-pc-windows-msvc`（`rust-toolchain.toml` 指定 1.98.1，rustup 自动安装）、VS 2022 Build Tools（linker `10.0.26100.0`）。

```
cd apps/launcher
cargo check --release      # 通过
cargo build --release      # 通过，产物 10,520,576 B
```

产物 `target/release/larpcity-launcher.exe`：

- 大小 10,520,576 B（官方原版 6,064,128 B；差值约 4.46 MB 为两份 Noto Sans SC 子集字体）
- SHA-256 `eb36e69e69dfaa6a31b742271d8db44849189a4fad98f499526519f63f5fb813`（zh.2 修复后重建；zh.1 为 `28051ba3e379126efa23d19f60289e670f1b7f890f60c850eb86807f46638093`）

界面巡检：`larpcity-launcher.exe --demo <全新空目录> --screenshots <输出目录>` 在演示沙箱中自动走过 24 个画面/窗口尺寸/150% 缩放（深色 + 浅色各一套，共 48 张 PNG），已逐张核对：中文无缺字方块、无截断遮挡、深浅色对比正常、1024×640 与 150% 布局正常、Ctrl+K 搜索可用中文结果显示。注意 `--demo` 生成的演示控制台里，模拟游戏本身打印的英文（`LarpCity demo build - this is a stand-in...`）是上游演示脚本输出，不属于启动器界面文案。

**未验证**：真实存档目录下的完整安装 / 更新 / 回退 / 下载流程（界面与交互路径验证均来自演示沙箱）；上游 `cargo test`（其断言英文文案，汉化后文案类断言会失败，未逐条适配）。

## 许可

- 上游启动器源码：GPL-3.0-or-later。
- 本汉化修改：GPL-3.0-or-later（与上游一致）。
- Noto Sans SC：SIL OFL 1.1。
- Inter（上游自带）：SIL OFL 1.1。
- 致谢：LarpCity 项目及贡献者；Hi_Voltag3（launcher 设计）；owsware（外观、徽标与字标）。

## zh.2 修复（2026-12-27，建议所有 rc.3 用户更新）

初版 zh.1 的词典把 `core/settings_schema.rs` 中作为配置**取值**的英文单词（`off` / `on` / `windowed` / `performance` / `classic` / `small` / `default`）也当作显示文案替换成了中文，导致：

- 设置页写回 `user.env` / `options.ini` / `controls.ini` 的取值会变成中文（如 `LARP_DISPLAY_MODE=窗口化`、`frame_rate...`、`profile=经典 PC`、`LARP_CRASH_DUMP=小型`、`LARP_REFLEX=开启`、`LARP_UPSCALER=关闭`、`LARP_FRAME_GENERATION=关闭`、`stream_budget=default（默认）` 校验失效）；
- LARP 不认这些值，表现为对应设置不生效或回退。

zh.2 已从上游原版 `settings_schema.rs` 重新生成，只翻译显示字段：官方 53 组 `("value","label")` 第一项（取值）完全一致，`v == "default"` 等判断保持英文原文。界面显示与 zh.1 相同。修复后 exe 10,520,576 B，SHA-256 `eb36e69e69dfaa6a31b742271d8db44849189a4fad98f499526519f63f5fb813`；v1.4-rc.4-zh 起已从源头避免该问题。
