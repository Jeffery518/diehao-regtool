# 叠号 · Muse 精简版

**简体中文** | [English](README.en.md)

基于 Tauri 2 构建的 **Muse 多开** 桌面工作台。

本项目**仅保留 Muse 平台**，已移除注册机（`muse-reg-tool`）集成、原作者交流群/赞助信息，以及其他多开平台（Hark、Cue、小豆、ChatGPT Dot、Instinct、Grok Bot、自定义站点），并针对 **Windows 低内存场景** 调整了默认保活与轻量模式策略。

---

## 核心功能

### 1. Muse 多账号隔离与轻量原生协议
- **独立会话隔离**：Windows 使用独立 WebView2 `UserDataFolder`，macOS/iOS 使用独立 `WKWebsiteDataStore`，Android 使用 WebView `MULTI_PROFILE`。
- **⚡ 轻量原生协议模式（推荐，省内存）**：通过 `Noise_XX_25519_AESGCM_SHA256` 加密 WebSocket + Protobuf 原生直连对话与富媒体回传，无需为每个账号驻留网页 WebView。
- **Cookie 导入默认轻量**：通过 Cookie 导入的 Muse 账号默认开启轻量模式（`lightweightChat: true`），需要网页端时可点击账号旁的 ⚡ 按钮随时切换。
- **额度同步与智能切号**：同步额度明细、额外额度与重置时间，支持按额度排序、智能切号与悬浮明细卡。

### 2. 代理池（Built-in sing-box）
- 支持单账号独立 `HTTP / HTTPS / SOCKS5` 代理。
- 内置 `sing-box` sidecar，支持 Clash YAML / Base64 订阅节点解析、测速、动态轮换与全局前置二级中转。

### 3. 电脑操控（Computer Use，Muse 可用）
- 保留 [`src-tauri/src/desktop_tools.rs`](src-tauri/src/desktop_tools.rs) 原生电脑操控工具（UI 树识别、截屏识图、键鼠操控、剪贴板、应用启动、文件读写、Shell 命令、浏览器控制与文件回传）。
- 内置分级安全审批策略、前台应用黑名单与急停快捷键（`Cmd/Ctrl+Shift+Esc`）。

### 4. Windows 内存占用默认优化
- 默认后台保活网页窗口上限：由 `10` 降为 **`2`**（`DEFAULT_WARM_DESKTOP_VIEWS = 2`）。
- 默认后台空闲自动回收时间：由 `30 分钟` 降为 **`10 分钟`**（`DEFAULT_IDLE_RECLAIM_MINS = 10`）。
- 在设置中可进一步点击「一键全部切轻量」，或将后台静默检测间隔设为 `0`（仅手动刷新）。

### 5. 其他保留能力
- 多账号/Muse 群聊协作、富媒体收发与 PDF 预览。
- 全局 Markdown 笔记本（支持 AI 读写审批与撤销）。
- 中英文界面切换、界面缩放（`70%–150%`）、消息通知与提示音。
- `.maam` 加密备份、局域网扫码直传、WebDAV 与自建实时同步服务。
- 源码中亦保留本地/外部 MCP 桥接、浏览器伴侣扩展（`browser-extension/`）与外部消息通道（微信/QQ）模块。

---

## 本地构建与安装（Windows）

### 方式一：GitHub Actions 云端打包（推荐，免装 Rust）
打开仓库 **Actions → Build desktop (regtool integration) → Run workflow**，选择 `windows` 即可在云端生成 Windows 安装包（下载 `Artifacts` 中的 `.exe` 安装到目标盘符，如 E 盘）。

### 方式二：本地源码打包
前置要求：Node.js 22+、Rust 1.85+（Windows 需 MSVC Build Tools）、WebView2 Runtime。

```powershell
git clone https://github.com/Jeffery518/diehao-regtool.git
cd diehao-regtool

# 可选：指定 Rust 编译输出目录，减少 C 盘占用
$env:CARGO_TARGET_DIR = "E:\diehao-regtool\src-tauri\target"

npm install
npm run tauri build
```

打包完成后，双击 `src-tauri\target\release\bundle\nsis\` 下的 `.exe` 安装即可。

---

## 开发测试命令

```bash
npm install
npm run build                                        # 前端类型检查与构建
npm run tauri -- dev                                 # 开发模式
cargo test --manifest-path src-tauri/Cargo.toml --lib # Rust 单元测试
```

---

## 开源协议

基于 [Apache-2.0](LICENSE) 协议开源。
