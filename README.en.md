# Diehao · Muse-Only Edition (`diehao-regtool`)

[简体中文](README.md) | **English**

A stripped-down Tauri 2 desktop workbench focused on **Muse multi-account management** and the **`muse-reg-tool` console** (forked from [multi-agent-account-manager](https://github.com/ldjx7/multi-agent-account-manager)).

This repository **keeps only Muse** (Hark, Cue, Xiaodou, ChatGPT Dot, Instinct, Grok Bot, and custom sites are removed from the active provider registry and UI) and lowers default warm WebView limits for **Windows low-memory usage**.

---

## Features Actually Included

- **Muse multi-account isolation**: Separate WebView2 (`UserDataFolder`) / `WKWebsiteDataStore` / Android `MULTI_PROFILE` containers per account.
- **Lightweight native protocol mode (default for Cookie/regtool imports)**: Uses `Noise_XX_25519_AESGCM_SHA256` encrypted WebSocket + Protobuf (`src-tauri/src/protocol_muse.rs`) so accounts don't need to keep a browser WebView resident in memory.
- **`muse-reg-tool` console & `icloud-mail` pool** (`src/regtool.ts`, `src-tauri/src/regtool.rs`):
  - Requests are proxied through Rust (`regtool_request`, restricted to `http/https` and `/api/*` paths) to avoid CORS / mixed-content issues.
  - Manage invites, view registered accounts, start/stop registration tasks, and reuse built-in proxy pool nodes (`regtool_resolve_proxy_nodes`).
  - Query `icloud-mail` leases and OTP codes (`/api/v1/pool/*` with Bearer key).
  - One-click import of activated Muse accounts (deduplicated by email, lightweight mode enabled by default).
- **Built-in proxy pool (`sing-box`)**: Per-account `HTTP / HTTPS / SOCKS5` proxy, Clash YAML / Base64 subscriptions, node selection, rotation, and two-hop relay.
- **Computer Use (`src-tauri/src/desktop_tools.rs`)**: Retained for Muse (UI tree, screenshots, mouse/keyboard, clipboard, shell, file read/write, browser control) with approval policies, foreground-app blocklist, and emergency stop (`Cmd/Ctrl+Shift+Esc`).
- **Low-memory defaults**:
  - `DEFAULT_WARM_DESKTOP_VIEWS = 2` (down from `10`)
  - `DEFAULT_IDLE_RECLAIM_MINS = 10` (down from `30`)
- **Other retained utilities**: group chat, Markdown notes, i18n (zh-CN / en), UI zoom (`70%–150%`), notifications/sounds, encrypted `.maam` backups, LAN/WebDAV/self-hosted sync, plus MCP/browser-extension/IM source modules.

> Note: Some upstream legacy protocol source files still exist in `src-tauri/src/` for minimal-diff compatibility, but only **Muse** is enabled in `providers.rs`, `snapshot_from_locked`, and the UI.

---

## Build & Install (Windows)

Prerequisites: **Node.js 22+**, **Rust 1.85+** (MSVC Build Tools), and **Microsoft Edge WebView2 Runtime**.

```powershell
git clone https://github.com/Jeffery518/diehao-regtool.git
cd diehao-regtool

# Optional: place Rust build artifacts on a non-system drive
$env:CARGO_TARGET_DIR = "E:\diehao-regtool\src-tauri\target"

npm install
npm run tauri build
```

Run the generated installer under `src-tauri\target\release\bundle\nsis\` and pick your target install folder (e.g., on `E:\`).

## Development & Tests

```bash
npm install
npm run build                                        # Frontend type-check & build
npm run tauri -- dev                                 # Dev mode
cargo test --manifest-path src-tauri/Cargo.toml --lib # Rust unit tests
```

This repository does **not** bundle the `muse-reg-tool` or `icloud-mail` backend servers; configure your own service URL in the console.

## Credits & License

- Upstream: [ldjx7/multi-agent-account-manager](https://github.com/ldjx7/multi-agent-account-manager)
- License: [Apache-2.0](LICENSE)
