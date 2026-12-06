# Clarity Lens

**See it. Select it. Understand it.**

Clarity Lens is a privacy-first Windows desktop visual exploration assistant. Invoke the app, select a region of your screen, inspect the captured image locally, and choose whether to extract text, search, or request an AI explanation.

> **Status: active development / early prototype.** This repository contains a real Tauri 2 desktop application and React interface. GitHub Actions are configured to build Windows installers, but a successful CI build is not the same as a manually verified Windows installation. No public installer release is claimed until a tagged release has actually published its assets.

## Repository

- `apps/web` — React + TypeScript interface, hostable product site, release-aware Windows download center, capture preview, OCR and AI interaction.
- `apps/desktop` — Tauri desktop package.
- `apps/desktop/src-tauri` — Rust commands, Windows integration, tray and capture implementation.
- `docs` — architecture, development and security notes.
- `.github/workflows` — CI and tagged Windows release workflows.

## Implemented foundation

- React 18, TypeScript and Vite frontend.
- Tauri 2 desktop shell with Rust native commands.
- Windows system-tray menu for opening the app, starting selection and quitting.
- Windows upper-left corner double-right-click activation target (32 × 32 screen pixels, 500 ms double-click interval).
- Transparent, always-on-top full-screen selection overlay with draw, move, resize, explicit capture confirmation, visible cancellation and Escape cancellation.
- Native still-image capture of the selected region using XCap, targeting the primary monitor.
- Local PNG preview and explicit user-triggered PNG export.
- Optional English OCR using Tesseract.js; OCR runs locally after its engine/language assets are obtained.
- User-mediated Google AI Mode handoff: save the capture and attach it yourself in Google's interface. Clarity Lens does not automate Google account actions or claim access to an undocumented Lens API.
- Optional OpenAI Responses API image analysis using a user-owned key stored in Windows Credential Manager.
- Per-capture consent before the selected image is sent to OpenAI; the request uses `store: false`.
- GitHub Actions workflow for website checks and Windows installer build artifacts; a separate workflow publishes installer assets on version tags.

## Known limitations

- The selection overlay currently targets the primary display. Multi-monitor selection and robust per-monitor DPI mapping are not implemented.
- The activation gesture is currently fixed to the upper-left 32 × 32 px region; configurable zones and gesture sensitivity are not implemented.
- A default Ctrl+Shift+Space global shortcut is registered through the official Tauri global-shortcut plugin when the desktop UI starts; user-configurable shortcut settings are not implemented yet.
- Selection supports drawing, moving and resizing the rectangle; aspect-ratio locking and adjustable presets are not implemented.
- Capture output is currently PNG. JPEG/WebP export, annotation and image clipboard support are not implemented.
- OCR currently offers English only. Afaan Oromo and Amharic OCR/localized UI are not implemented.
- Google image search is a manual user-mediated handoff, not an automated image upload.
- AI model selection, voice input, cloud history, Supabase authentication/sync, and a complete user settings dashboard are not implemented.
- Capture is limited by operating-system and application restrictions. Protected surfaces are not bypassed.
- The application has not been claimed as tested on physical Windows 10 and Windows 11 devices. See [implementation status](docs/IMPLEMENTATION-STATUS.md).

## Development

See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) for prerequisites and commands.

Typical commands from the repository root:

```bash
npm install
npm run dev:web
npm run typecheck
npm run build
```

On Windows with Rust, Microsoft C++ Build Tools and WebView2 installed:

```bash
npm run tauri:dev
npm run tauri:build
```

## Privacy and security

- No continuous screen recording or covert capture is intended.
- A still capture begins only after the user invokes Clarity Lens and selects a region.
- Captures remain in the local app session unless the user explicitly exports them or chooses an external AI/search action.
- The optional OpenAI action transmits the selected image only after the user gives explicit per-capture consent.
- The user-owned OpenAI key is stored using Windows Credential Manager, not in frontend source or a committed environment file.
- No attempt is made to bypass protected application surfaces, exam environments, screen-recording restrictions or operating-system security controls.
- Optional future cloud history must remain opt-in and protected by per-user access controls/RLS.

See [docs/SECURITY.md](docs/SECURITY.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), and [implementation status](docs/IMPLEMENTATION-STATUS.md).

## Website hosting and downloads

The Vite website in `apps/web` is a static frontend and can be hosted on a static web host after `npm run build --workspace @clarity-lens/web`. The Download Center checks the public GitHub Releases API and displays only `.exe`/`.msi` assets attached to the latest published release. If no release or installer exists, it displays a Coming Soon state and links to the releases page. CI artifacts are temporary workflow outputs, not public product releases. A hosted website does not make native desktop capture available inside a browser; screen capture remains a desktop-app feature subject to OS/application permissions.

## License

No license has been selected yet. All rights reserved until a license file is added. Third-party projects and dependencies retain their own licenses.
