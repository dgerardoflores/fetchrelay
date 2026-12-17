# FetchRelay desktop with Tauri

The desktop frontend uses React, plain CSS and Tauri 2. Tauri uses the operating system's WebView, including WKWebView on macOS. The application does not bundle Chromium, Electron or a code-editor framework.

## Development

Install Node.js, Rust and the Tauri prerequisites for your platform. On macOS, install the Xcode command line tools.

```sh
npm ci
npm run tauri -- dev
```

Build a native application with

```sh
npm run tauri -- build
```

The frontend can be checked independently with `npm run build`. Run `cargo check --locked --manifest-path src-tauri/Cargo.toml` to check the Rust bridge. The standalone Vite server does not provide the Tauri IPC bridge.

## Architecture

- `web/` contains the React workspace and CSS with system light/dark colors.
- `src-tauri/` owns the native window and typed IPC commands.
- The existing Rust crates provide HTTP, scripts and SQLite persistence.
- The existing Iced application remains available during the migration.

Both desktop versions use the same workspace database and lock. Close the other instance to obtain write access. The Tauri interface currently covers requests, collections, environments, variables, scripts and responses. Import/export, WebSockets, history, Git sync and other advanced Iced screens still need migration before the old interface can be retired.

## Interface reference

The adjustable request/response divider is adapted from
[ApiArk's PanelDivider](https://github.com/berbicanes/apiark/blob/46ba45a/apps/desktop/src/components/ui/panel-divider.tsx).
Its MIT notice is included in `third-party-notices/ApiArk.txt`. The layout
can be switched between side-by-side and stacked using the button beside the
request tabs. Drag the divider to resize the panes or double-click to reset it.
ApiArk uses its own visual style and a heavier editor stack. FetchRelay keeps its
own styling and lightweight text editors.

## Gostman visual reference

The compact request toolbar and paired-field editor are adapted from
[Gostman's RequestBar and KeyValueEditor](https://github.com/kunalgoesbyken/gostman/tree/6f5823a/gostman-gui/frontend/src/components/request),
under the MIT license. See `third-party-notices/Gostman.txt`. FetchRelay keeps its
Rust backend and Tauri shell. No Go, Wails or Electron dependencies were added.
