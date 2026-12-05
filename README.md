# Clarity Lens

**Clarity Lens** is a privacy-first Windows desktop visual exploration assistant. Its goal is to let people deliberately select a screen region and then search, extract text, and understand that content with AI.

> **Development status:** early prototype. The web landing page builds successfully in GitHub Actions. The Tauri desktop implementation is being developed and is not yet a published, user-tested Windows application.

## Implemented foundation
- React + TypeScript + Vite website.
- Tauri 2 + Rust desktop application shell.
- Windows global shortcut registration: `Ctrl + Shift + Space`.
- System-tray menu actions to open the app, start region selection, or quit.
- Transparent, always-on-top selection window with drag rectangle and Escape/cancel controls.
- CI checks for the website and a Windows desktop build.

The selection prototype currently reports the selected rectangle's window-relative coordinates. **It does not yet capture the underlying desktop pixels or produce a screenshot.** Multi-monitor/DPI-aware coordinate mapping is still planned.

## Planned capabilities
- Native screen-region capture with preview, cancel and recapture.
- Image crop, resize, annotation, clipboard and export.
- OCR and editable extracted text.
- Supported user-mediated visual-search handoff and web text search.
- AI vision explanations, translation, summaries and follow-up questions.
- Explicit-save local history; optional cloud sync only with consent.
- English, Afaan Oromo and Amharic localization.

## Development
See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) for prerequisites and commands.

## Privacy and security
- No continuous screen recording, keylogging, or covert monitoring.
- No screenshot upload without an explicit user action.
- Do not bypass protected surfaces or exam/proctoring controls.
- Never place provider secrets in frontend code, Git history, or installers.
- Optional cloud history must remain opt-in and protected by row-level security.

See [docs/SECURITY.md](docs/SECURITY.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## License
No license has been selected yet. All rights reserved until a license file is added.
