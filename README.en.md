# Diehao · Muse-Only Edition

[简体中文](README.md) | **English**

A stripped-down Tauri 2 desktop workbench focused on **Muse multi-account management**.

This repository **keeps only Muse** and has removed the `muse-reg-tool` console integration, original author community/sponsor info, and other platforms (Hark, Cue, Xiaodou, ChatGPT Dot, Instinct, Grok Bot, custom sites), with lowered warm WebView defaults for **Windows low-memory usage**.

---

## Features

- **Muse multi-account isolation**: Separate WebView2 (`UserDataFolder`) / `WKWebsiteDataStore` / Android `MULTI_PROFILE` containers per account.
- **Lightweight native protocol mode (default for Cookie imports)**: Uses `Noise_XX_25519_AESGCM_SHA256` encrypted WebSocket + Protobuf (`src-tauri/src/protocol_muse.rs`) so accounts don't need a resident browser WebView.
- **Built-in proxy pool (`sing-box`)**: Per-account `HTTP / HTTPS / SOCKS5` proxy, Clash YAML / Base64 subscriptions, node selection, rotation, and two-hop relay.
- **Computer Use (`src-tauri/src/desktop_tools.rs`)**: Retained for Muse (UI tree, screenshots, mouse/keyboard, clipboard, shell, file read/write, browser control) with approval policies, blocklist, and emergency stop (`Cmd/Ctrl+Shift+Esc`).
- **Low-memory defaults**:
  - `DEFAULT_WARM_DESKTOP_VIEWS = 2` (down from `10`)
  - `DEFAULT_IDLE_RECLAIM_MINS = 10` (down from `30`)
- **Other retained utilities**: group chat, Markdown notes, i18n (zh-CN / en), UI zoom (`70%–150%`), notifications/sounds, encrypted `.maam` backups, LAN/WebDAV/self-hosted sync, plus MCP/browser-extension/IM source modules.

## Build & Install (Windows)

### Option 1: GitHub Actions cloud build (recommended, no local Rust needed)
Go to **Actions → Build desktop (regtool integration) → Run workflow**, choose `windows`, then download the `.exe` installer from **Artifacts**.

### Option 2: Local build
Prerequisites: **Node.js 22+**, **Rust 1.85+** (MSVC Build Tools), and **WebView2 Runtime**.

```powershell
git clone https://github.com/Jeffery518/diehao-regtool.git
cd diehao-regtool
$env:CARGO_TARGET_DIR = "E:\diehao-regtool\src-tauri\target"
npm install
npm run tauri build
```

Run the installer under `src-tauri\target\release\bundle\nsis\`.

## Development & Tests

```bash
npm install
npm run build
npm run tauri -- dev
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

## License

[Apache-2.0](LICENSE)
