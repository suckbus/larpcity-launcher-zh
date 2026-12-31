# Changelog

## v1.4.2-zh (2026-12-31)

跟进官方 LarpCity **v1.4.2 正式版**（Stable；相对 v1.4.1 25 个提交；启动器源码 46,978 行 / 92 文件 → 50,098 行 / 96 文件）。官方启动器仍无语言选项，本次从上游 tag `v1.4.2`（`989b834956`）源码重新汉化编译。

- 迁移 v1.4.1 词典并逐文件补译/更新 1.4.2 文案：**主页旧版自定义开关提示**（显示/隐藏、列表、不带这些设置启动、恢复它们、保持略过与备份副本手动处理）、**Benchmark 1% low 最慢帧说明**及结果标签、设置页 **Intel XeSS 超分辨率 / XeSS 帧生成**说明、缺失 `shader-replace` 改为“版本 → 修复 / FULL 包恢复”提示、链接存档备份拦截与备份前检查错误、游戏运行时安装恢复/首次设置写入/操控更改提示、取消下载提示。
- 设置表取值保持英文原值（与上游逐项比对一致：19 个选项块、78 组 `("value","label")` 首项一致，64 个 `LARP_*` 键名一致）；`gamesettings::NEW_FILE` 文件识别标记保持英文原文。
- 预编译 release exe：11,608,064 B，SHA-256 `9b49046887385aecc68b733d6437c11c0a7133b9f3514507d8ad7843c2aa01b7`；`--demo --screenshots` 64 张界面巡检通过；独立源码包（补充 `crates/larp-core/src/xess_files.rs`）干净构建通过。

## v1.4.1-zh (2026-12-30)

跟进官方 LarpCity **v1.4.1 正式版**（Stable；相对 v1.4.0 合并 241 个 PR；启动器源码 37,325 行 / 83 文件 → 46,978 行 / 92 文件）。官方启动器仍无语言选项，本次从上游 tag `v1.4.1`（`5248917501`）源码重新汉化编译。

- 迁移 v1.4.0 词典并逐文件补译/更新 1.4.1 文案：**Benchmark 基准测试**（主页按钮、运行阶段、完成/无结果/中断提示、结果卡片与复制摘要）、**大页内存**设置与权限状态提示、**显卡驱动着色器存储**显示与清空（NVIDIA/AMD）、电脑检查新增 **Resizable BAR** 检查、设置页新增**允许撕裂 / 景深 / 灯光阴影距离 / 纹理与模型流式加载（MiB）/ 总显存预算（MiB）**、安全模式与 Streamline/MFG Unlocker 说明更新、主页窄屏布局与小型显卡配置提示、下载/日志/错误提示更新。
- 设置表取值保持英文原值（与上游逐项比对一致：19 个选项块、76 组 `("value","label")` 首项一致，64 个 `LARP_*` 键名一致）。
- 更新 `assets/locales-zh.json`：同步 1.4.1 对 `recommend.advice.small_card` 的“图形”选项卡更新，并按 1.4.1 新英文重译官方中文缺失的 `recommend.why.tex_1`（仍为 43 条）。
- 预编译 release exe：11,512,832 B，SHA-256 `5fea5029f5de99b08b34c3171a1cf685bbf9c446802980ed4398238eb2e1fc76`；`--demo --screenshots` 64 张界面巡检通过；独立源码包（补充 `crates/larp-game/src/settings_aliases.rs` 与 `settings_values.rs`）干净构建通过。

## v1.4.0-zh (2026-12-28)

跟进官方 LarpCity **v1.4.0 正式版**（稳定版；相对 rc.4 合并 156 个 PR；启动器源码 37,325 行 / 83 文件，rc.4 为 31,478 行 / 65 文件）。官方启动器仍无语言选项，本次从上游 tag `v1.4.0`（`ebb48959a3`）源码重新汉化编译。

- 迁移 rc.4 词典并逐文件补译 1.4.0 新增与改写文案：电脑检查页（内存余量、页面文件、内存容量与频率、显卡/驱动、NVIDIA 着色器堆与缓存、磁盘、Windows 版本、电源计划）、五步首次引导（新增电脑检查/推荐设置步骤）、主页提示与开始游戏前危险确认、自动存档副本与“保留”、磁盘空间统计与旧着色器清理、NVIDIA 着色器堆状态与复制命令、自定义设置文件入口、游戏失败原因说明与“收集日志”、节能模式警告、设置页新字段与 16:10 分辨率选项等。
- 设置表取值保持英文原值（与上游逐项比对一致）。
- 更新 `assets/locales-zh.json` 至 1.4.0 的 43 条推荐说明（同步官方 3 条更新并补齐 4 条新键）。
- 预编译 release exe：11,271,168 B，SHA-256 `e99b0f91d35f4167a1769373e4aebe5eaa76a0cbb56daf134991577dde473e25`；`--demo --screenshots` 64 张界面巡检通过；独立源码包（含新增 `crates/larp-pccheck`）干净构建通过。

## 文档与署名调整（2026-12-27）

- README 作者 B 站行统一为 Markdown 链接写法：`> 作者 B 站：[DDBirds](https://space.bilibili.com/192426856)`。
- 文档只保留上游项目名称：移除 README、`THIRD_PARTY_NOTICES.md` 与两份 `NOTES.md` 中的上游仓库 / 发布页链接，构建命令的 clone 地址改为占位符。
- README「致谢与许可」、`THIRD_PARTY_NOTICES.md` 与 Release 说明补充对 LarpCity 项目及贡献者（含 Hi_Voltag3、owsware、字体作者）的致谢。
- 修正 `v1.4-rc.4/NOTES.md` 中源码包名与实际附件名不一致的问题（`larpcity-launcher-zh-src-v1.4-rc.4.zip`）。

## 附件命名调整（2026-12-27）

- Release 的 exe 附件统一为 `larpcity-launcher.exe`（与目标文件名一致，下载后直接覆盖 `Larp\larpcity-launcher.exe` 即可，无需改名）：`v1.4-rc.4-zh`、`v1.4-rc.3-zh` 每个 Release 现只保留 `larpcity-launcher.exe` 与源码 zip 两个附件；旧的带版本后缀附件、rc.3 的 zh.1 缺陷版 exe 与旧源码包已删除。
- README 顶部新增作者 B 站：<https://space.bilibili.com/192426856>。

## v1.4-rc.4-zh (2026-12-27)

跟进官方 LarpCity **v1.4-rc.4**（[Test]，相对 rc.3 合并 379 个 PR；启动器 31,478 行 / 63 文件 +18,081/−535）。官方启动器仍无语言选项，本次从上游 tag `v1.4-rc.4`（`794fb7151d`）源码重新汉化编译。

- 迁移 rc.3 词典并补译约 400 余处新增文案：首次引导 4 步（新增全屏/窗口）、推荐设置与还原对话框（含 39 条推荐说明 `assets/locales-zh.json`）、小型显卡配置、导入现有存档、双 PC 存档同步、游戏文件检查、旧着色器缓存复制、新文件夹版本提示、游戏运行时最小化、F10 协同设置、启动诊断与安全模式提示。
- 新增设置项汉化：性能面板背景/颜色（含 10 种配色名）、小型显卡配置、渐进式键盘油门与刹车等；设置表取值全面保持英文原值。
- 修正 rc.3 遗留的配置值误翻问题（从上游原版 `settings_schema.rs` 重建，仅翻显示字段）。
- 预编译 release exe：11,074,560 B，SHA-256 `2ae5e97b48e7333caab153b4ea5657c67cc3129745bcb78ec0cd374c04b13dfa`；`--demo --screenshots` 56 张界面巡检通过；独立源码包干净构建通过。

## v1.4-rc.3-zh.2 (2026-12-27)

- **修复**：设置页写回值被误翻。初版把 `settings_schema.rs` 中作为配置取值的 `off` / `on` / `windowed` / `performance` / `classic` / `small` / `default` 一并替换为中文，导致写入 `user.env` / `options.ini` / `controls.ini` 的值不被 LARP 识别（如 `LARP_DISPLAY_MODE=窗口化`、`profile=经典 PC`、`LARP_CRASH_DUMP=小型`、`LARP_REFLEX=开启`、`LARP_UPSCALER=关闭`、`LARP_FRAME_GENERATION=关闭`、`stream_budget=default（默认）` 校验失效）。
- 修复后从上游原版重建 `settings_schema.rs`，只翻显示字段；53 组取值与上游逐项一致，`v == "default"` 等判断保持英文原文。界面显示不变。
- 预编译 exe 重建：10,520,576 B，SHA-256 `eb36e69e69dfaa6a31b742271d8db44849189a4fad98f499526519f63f5fb813`（旧 zh.1 为 `28051ba3…38093`）。建议所有 rc.3 用户换用 zh2 附件。

## v1.4-rc.3-zh.1 (2026-12-23)

首个版本，针对官方 LarpCity **v1.4-rc.3** 引入的新桌面启动器 `larpcity-launcher` 0.1.0。

- 汉化启动器全部界面：首次引导 3 步、主页、模组（已安装 / 浏览模组）、成就、设置页全部区块与 36 项设置、控制台、版本、关于、Ctrl+K 搜索、确认对话框。
- 汉化全部通知 / 错误 / 状态文案：下载与 SHA-256 校验、解压校验、安装 / 更新 / 回退、存档备份与恢复、模组开关与拖放、脚本钩子提示、配置文件读取失败提示、网络错误、Discord 状态、更新检查、版本列表解析等。
- 汉化内置模组目录 `assets/mods-catalog.json`：11 个分类、36 个模组的简介、说明、依赖与许可描述。
- 嵌入 Noto Sans SC 子集字体（Regular / Bold，GB2312 + 标点 + 箭头与符号区，OFL 1.1），补足 egui 默认字体缺失的 CJK 字形。
- 预编译 release exe：10,520,576 B（zh.1 哈希 `28051ba3e379126efa23d19f60289e670f1b7f890f60c850eb86807f46638093`）。
