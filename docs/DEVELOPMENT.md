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

## Desktop shell
On Windows, after the prerequisites are installed:

```bash
npm install
npm run tauri:dev
npm run tauri:build
```

The current desktop target is a Tauri window that loads the shared frontend. This is a foundation only; it does not yet provide native screen capture, a global hotkey, OCR, or AI processing.

## Configuration and secrets
Copy `.env.example` to `.env.local` only for public client configuration. Do not put an OpenAI secret in a `VITE_*` variable. A production provider integration must use a protected server endpoint or an OS credential store for a user-owned key.
