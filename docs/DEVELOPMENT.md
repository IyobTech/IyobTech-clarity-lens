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

The current desktop prototype registers `Ctrl + Shift + Space`, adds a system-tray menu, and opens a transparent, always-on-top selection window. Drag to draw a rectangle; press Escape or the close control to cancel. After selection, the overlay is hidden, XCap captures the matching region from the primary monitor, and the app shows a local PNG preview. English OCR is available through Tesseract.js; its WASM engine and language data are downloaded on first use, while the selected image is processed in the app and is not sent to an OCR service. The capture can be exported as a PNG, and recognized text can be copied or explicitly opened as a Google text search.

**Current limitations:** selection currently targets the primary display only. The primary monitor scale factor is applied, but multi-monitor targeting and per-monitor DPI mapping are not implemented. Afaan Oromo and Amharic OCR, image annotation, and image clipboard support are not part of this milestone. The Windows desktop includes an opt-in OpenAI Responses API vision action: save a user-owned API key to Windows Credential Manager, check the per-capture consent box, then click Analyze. The request uses store=false; the selected image and optional OCR text are sent to OpenAI. Follow-up questions are supported within the current capture session; the conversation is not persisted. Captures otherwise remain local unless the user explicitly exports them or opens an external search.

## Configuration and secrets
Copy `.env.example` to `.env.local` only for public client configuration. Do not put an OpenAI secret in a `VITE_*` variable. A production provider integration must use a protected server endpoint or an OS credential store for a user-owned key.

## CI
GitHub Actions validates the website on Ubuntu and runs a Windows Tauri build. The release workflow is separate and publishes installer files only when a version tag beginning with `v` is pushed.
