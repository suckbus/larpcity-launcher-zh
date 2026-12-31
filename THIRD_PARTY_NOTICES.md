# Third-party notices

本仓库是 LarpCity 官方启动器 `larpcity-launcher` 的**非官方**简体中文汉化。仓库中修改自上游的部分与预编译 `larpcity-launcher.exe` 均按上游许可证 **GPL-3.0-or-later** 提供。

## LarpCity / LARP

- 项目：LarpCity（LARP）
- 源码基线：标签 `v1.4-rc.3`（`5b93652c714aeb6d8fda39e1b26be3501d85e054`）、`v1.4-rc.4`（`794fb7151d08cc192cee9cf484ca7f388ecf7731`）、`v1.4.0`（`ebb48959a3fd4e74c106b553cb2f05758caab261`）、`v1.4.1`（`52489175017a73086b7edfd1cc6780c1e249c3ff`）与 `v1.4.2`（`989b834956470a50ac24864e9414e63c8f294b34`）
- 许可：GPL-3.0-or-later（全文见仓库根目录 `LICENSE`）
- 启动器说明（上游 `apps/launcher/README.md`）：后端沿用 Hi_Voltag3 的 launcher 设计；外观、徽标与字标由 owsware 制作。
- 本仓库保留了上游的启动器源代码、构建配置与图片资源（`badge-256.png`、`mark-128.png`、`wordmark-mono.png`、`wordmark-pink.png`），未作修改；汉化修改仅限界面文案、内置模组目录文案与字体配置。

## 字体

- **Inter**（`Inter-Regular.ttf`、`Inter-SemiBold.ttf`、`Inter-Bold.ttf`，上游自带）：The Inter Project Authors，SIL Open Font License 1.1（见 `v1.4-rc.3/src/assets/fonts/OFL.txt`）。
- **推荐设置说明**（`v1.4.2/src/assets/locales-zh.json`）：43 条 `recommend.*` 文本（1.4.2 未改动键，沿用 `v1.4.1/src/assets/locales-zh.json` 的译文：同步了 1.4.1 的 `recommend.advice.small_card` 并重译官方中文缺失的 `recommend.why.tex_1`）。`v1.4.0/src/assets/locales-zh.json` 为 43 条（21 条与上游 `locales/zh-CN.json` 一致，其余 22 条由本汉化补齐或更新）。`v1.4-rc.4/src/assets/locales-zh.json` 为 39 条（16 条来自上游官方中文，23 条本汉化翻译）。
- **Noto Sans SC**（`NotoSansSC-Regular.ttf`、`NotoSansSC-Bold.ttf`，本仓库新增子集）：© 2014-2021 Adobe (http://www.adobe.com/), with Reserved Font Name 'Source'；SIL Open Font License 1.1（见 `v1.4-rc.3/src/assets/fonts/OFL-NotoSansSC.txt`）。由系统自带可变字体 `NotoSansSC-VF.ttf` 在 wght=400 / 700 实例化并裁剪字符集得到，未修改字形轮廓。

## 声明

- 本仓库与 LarpCity 项目及其贡献者无关，不代表官方立场。
- 本仓库不包含任何游戏文件；启动器显示的游戏名称、图标与图片均读取自用户自己的游戏目录。
- 预编译 `larpcity-launcher.exe` 为本地自编译的未签名 release 构建，未使用上游的签名或发布基础设施。

## 致谢 / Acknowledgements

- 感谢 LarpCity 项目及其贡献者开源的官方启动器（`apps/launcher`）；启动器说明（上游 `apps/launcher/README.md`）注明后端沿用 Hi_Voltag3 的 launcher 设计，外观、徽标与字标由 owsware 制作。
- 感谢 Inter（The Inter Project Authors，SIL OFL 1.1）与 Noto Sans SC（Google / Adobe，SIL OFL 1.1）字体作者。