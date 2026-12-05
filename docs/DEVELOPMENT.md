# Development setup

## Prerequisites
- Node.js 20 or later and npm
- Rust stable via rustup
- Windows 10/11 for native desktop development
- Microsoft C++ Build Tools and WebView2 Runtime (Tauri prerequisites)

## Website
From the repository root:

```bash
npm install
npm run dev:web
npm run typecheck
npm run build
```

Vite binds to 127.0.0.1 for local development.

## Desktop shell and current selection prototype
On Windows, after the prerequisites are installed:

```bash
npm install
npm run tauri:dev
npm run tauri:build
```

The current desktop prototype registers `Ctrl + Shift + Space`, adds a system-tray menu, and opens a transparent, always-on-top selection window. Drag to draw a rectangle; press Escape or the close control to cancel. A completed selection currently emits its rectangle coordinates to the Tauri application event bus.

**Current limitation:** the selection overlay is not yet connected to native screenshot capture. The reported coordinates are relative to the overlay window, and multi-monitor/DPI-aware mapping is not implemented. Do not treat this prototype as a finished screen-capture feature.

## Configuration and secrets
Copy `.env.example` to `.env.local` only for public client configuration. Do not put an OpenAI secret in a `VITE_*` variable. A production provider integration must use a protected server endpoint or an OS credential store for a user-owned key.

## CI
GitHub Actions validates the website on Ubuntu and runs a Windows Tauri build. The release workflow is separate and publishes installer files only when a version tag beginning with `v` is pushed.
