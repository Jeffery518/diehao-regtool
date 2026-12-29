# 叠号 · Muse 精简版（diehao-regtool）

**简体中文** | [English](README.en.md)

基于 Tauri 2 构建的 **Muse 多开** 与 **注册机（`muse-reg-tool`）** 桌面工作台（由 [multi-agent-account-manager](https://github.com/ldjx7/multi-agent-account-manager) 精简而来）。

本项目**仅保留 Muse 平台**，移除了 Hark、Cue、小豆（豆包）、ChatGPT Dot、Instinct、Grok Bot 与自定义站点，并针对 **Windows 低内存场景** 调整了默认保活与轻量模式策略。

---

## 核心功能（当前仓库实际可用）

### 1. Muse 多账号隔离与轻量原生协议
- **独立会话隔离**：Windows 使用独立 WebView2 `UserDataFolder`，macOS/iOS 使用独立 `WKWebsiteDataStore`，Android 使用 WebView `MULTI_PROFILE`。
- **⚡ 轻量原生协议模式（推荐，省内存）**：通过 `Noise_XX_25519_AESGCM_SHA256` 加密 WebSocket + Protobuf 原生直连对话与富媒体回传，无需为每个账号驻留网页 WebView。
- **Cookie / 注册机导入默认轻量**：通过 Cookie 或注册机一键导入的 Muse 账号默认开启轻量模式（`lightweightChat: true`），需要网页端时可点击账号旁的 ⚡ 按钮随时切换。
- **额度同步与智能切号**：同步额度明细、额外额度与重置时间，支持按额度排序、智能切号与悬浮明细卡。

### 2. 注册机控制台（`muse-reg-tool`）与邮箱池
- 桌面端左侧栏及移动端「我的」页面内置注册机弹窗（[`src/regtool.ts`](src/regtool.ts) + [`src-tauri/src/regtool.rs`](src-tauri/src/regtool.rs)）。
- 所有请求通过 Rust `regtool_request` 命令转发（仅允许 `http/https` 且路径以 `/api/` 开头），绕开 CORS 与混合内容限制。
- 支持：
  - 连接用户自建的 `muse-reg-tool` 服务（默认不预设地址，自行填写并持久化）。
  - 管理邀请码、查看已注册账号列表、控制并发/目标/单 IP 上限/冷却参数发起注册。
  - **直接复用叠号代理池节点**（`regtool_resolve_proxy_nodes`）：订阅节点走本地 `sing-box` 入口，手动节点返回代理 URL。
  - 对接 `icloud-mail` 邮箱池（`/api/v1/pool/*`，Bearer Key 鉴权）查看租约与取验证码。
  - 已激活账号 **一键导入叠号 Muse 列表**（按邮箱去重提示，自动以轻量模式接入）。

### 3. 代理池（Built-in sing-box）
- 支持单账号独立 `HTTP / HTTPS / SOCKS5` 代理。
- 内置 `sing-box` sidecar，支持 Clash YAML / Base64 订阅节点解析、测速、动态轮换与全局前置二级中转。

### 4. 电脑操控（Computer Use，Muse 可用）
- 保留 [`src-tauri/src/desktop_tools.rs`](src-tauri/src/desktop_tools.rs) 原生电脑操控工具（UI 树识别、截屏识图、键鼠操控、剪贴板、应用启动、文件读写、Shell 命令、浏览器控制与文件回传）。
- 内置分级安全审批策略、前台应用黑名单与急停快捷键（`Cmd/Ctrl+Shift+Esc`）。

### 5. Windows 内存占用默认优化
- 默认后台保活网页窗口上限：由 `10` 降为 **`2`**（`DEFAULT_WARM_DESKTOP_VIEWS = 2`）。
- 默认后台空闲自动回收时间：由 `30 分钟` 降为 **`10 分钟`**（`DEFAULT_IDLE_RECLAIM_MINS = 10`）。
- 在设置中可进一步点击「Muse 一键全部切轻量」，或将后台静默检测间隔设为 `0`（仅手动刷新）。

### 6. 其他保留能力
- 多账号/Muse 群聊协作、富媒体收发与 PDF 预览。
- 全局 Markdown 笔记本（支持 AI 读写审批与撤销）。
- 中英文界面切换、界面缩放（`70%–150%`）、消息通知与提示音。
- `.maam` 加密备份、局域网扫码直传、WebDAV 与自建实时同步服务。
- 源码中亦保留本地/外部 MCP 桥接、浏览器伴侣扩展（`browser-extension/`）与外部消息通道（微信/QQ）模块。

---

## 目录结构

```text
.
├── src/                    # 前端（TypeScript + Vite）
│   ├── main.ts             # 主界面（已移除自定义站点入口）
│   └── regtool.ts          # 注册机 & icloud-mail 邮箱池控制台
├── src-tauri/              # Tauri 2 Rust 后端
│   └── src/
│       ├── providers.rs    # 仅启用 Muse 平台
│       ├── regtool.rs      # 注册机/邮箱池 HTTP 转发与代理节点解析
│       ├── protocol_muse.rs# Muse 原生加密协议直连
│       ├── desktop_tools.rs# 电脑操控工具（Muse 可用）
│       ├── singbox_sidecar.rs # 内置 sing-box 代理池
│       └── storage.rs      # 存储与默认保活/回收配置
├── browser-extension/      # Chromium 浏览器伴侣扩展
├── sync-server/            # 自建实时同步服务（Rust / Docker）
├── sync-server-cf/         # 自建实时同步服务（Cloudflare Workers）
└── relay-worker/           # 零知识加密中转 Worker
```

> 说明：为尽量减少侵入式改动并保持兼容，仓库中仍保留部分上游历史协议源码文件，但在 `providers.rs`、`snapshot_from_locked` 与界面中**仅启用并展示 Muse 平台**。

---

## 本地构建与安装（Windows）

### 环境要求
- Node.js 22+
- Rust 1.85+（Windows 需 MSVC Build Tools）
- Microsoft Edge WebView2 Runtime（Windows 11 默认自带）

### 打包步骤（推荐把编译缓存放 E 盘等非系统盘）

```powershell
git clone https://github.com/Jeffery518/diehao-regtool.git
cd diehao-regtool

# 可选：指定 Rust 编译输出目录，减少 C 盘占用
$env:CARGO_TARGET_DIR = "E:\diehao-regtool\src-tauri\target"

npm install
npm run tauri build
```

打包完成后，安装包位于：

```text
src-tauri\target\release\bundle\nsis\
```

双击 `.exe` 安装程序即可在向导中选择安装目录（如 E 盘）。

> 首次 `npm run tauri build` 会执行完整 Rust 编译，CPU 占用较高属正常现象；打包安装后日常运行不再触发编译。

### 开发调试命令

```bash
npm install
npm run build        # 仅构建/检查前端（tsc && vite build）
npm run tauri -- dev # 启动开发模式
cargo test --manifest-path src-tauri/Cargo.toml --lib # 运行 Rust 单元测试
```

---

## 使用提示（省内存）

1. 添加或从注册机导入 Muse 账号时，默认会直接走 **⚡ 轻量原生协议模式**。
2. 如果已有旧的 Muse 网页模式账号，可打开 **设置 → 智能与保活** 点击 **「一键全部切轻量」**。
3. 本仓库不内置 `muse-reg-tool` 或 `icloud-mail` 后端服务，注册机功能需配合你自行部署的服务地址使用。

---

## 许可与致谢

- 上游项目：[ldjx7/multi-agent-account-manager](https://github.com/ldjx7/multi-agent-account-manager)
- 开源协议：[Apache-2.0](LICENSE)
