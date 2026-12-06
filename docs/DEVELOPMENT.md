# Development setup

## Prerequisites
- Node.js 20 or later and npm
- Rust stable via rustup
- Windows 10/11 for native desktop development and manual testing
- Microsoft C++ Build Tools and WebView2 Runtime (Tauri prerequisites)

## Website and TypeScript checks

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

The current Windows build starts a narrowly scoped upper-left corner double-right-click trigger (32 × 32 screen-pixel target and 500 ms double-click interval), adds a system-tray menu, and opens a transparent, always-on-top selection window. The current code does **not** register the proposed Ctrl + Shift + Space global shortcut yet. The corner trigger is fixed and is not configurable in this milestone.

Drag to draw a rectangular selection; press Escape or the visible close control to cancel. After selection, the overlay is hidden, XCap captures the matching region from the primary monitor, and the app shows a local PNG preview. English OCR is available through Tesseract.js; its WASM engine and language data are downloaded on first use, while the selected screenshot is processed locally. The capture can be exported as a PNG, and recognized text can be copied or explicitly opened as a Google text search.

The Google AI Mode action is a user-mediated handoff: save the PNG and upload it yourself after Google AI Mode opens. Clarity Lens does not automate Google account interactions or claim to use a private/undocumented Lens API.

The Windows desktop includes an opt-in OpenAI Responses API vision action. Save a user-owned API key to Windows Credential Manager, check the per-capture consent box, then click Analyze. The request uses `store: false`; the selected image and optional OCR text are sent to OpenAI. Follow-up questions are supported within the current capture session; the conversation is not persisted.

## Current limitations

- Selection and capture currently target the primary display only. Multi-monitor targeting and robust per-monitor DPI mapping are not implemented.
- The activation zone and double-click interval are fixed in code.
- Existing selection rectangles cannot yet be moved or resized after drawing.
- PNG export is implemented; JPEG/WebP, image annotation and image clipboard support are not.
- OCR is English-only. Afaan Oromo and Amharic OCR and interface localization are not part of this milestone.
- Google visual search requires the user to upload the exported image manually.
- AI model choice is currently hardcoded and must be made configurable before a stable release.
- Captures otherwise remain local unless the user explicitly exports them or approves an external AI/search action.
- Capture can fail on protected or OS-restricted surfaces; the app must not attempt to bypass those restrictions.

See [IMPLEMENTATION-STATUS.md](IMPLEMENTATION-STATUS.md) for the milestone checklist.

## Configuration and secrets

Copy `.env.example` to `.env.local` only for public client configuration. Never put an OpenAI secret in a `VITE_*` variable, frontend bundle, repository, or installer. The current desktop flow stores a user-owned key in Windows Credential Manager. A shared product API key, if ever introduced, must be handled by a protected server-side integration.

## CI and releases

GitHub Actions validates the website on Ubuntu and builds the Tauri Windows application on a Windows runner. The CI workflow uploads temporary build artifacts. The separate release workflow publishes installer assets only when a version tag beginning with `v` is pushed. A green CI run is not a substitute for manual Windows installation and runtime testing.
