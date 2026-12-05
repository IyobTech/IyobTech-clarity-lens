# Clarity Lens

**Clarity Lens** is a privacy-first Windows desktop visual exploration assistant. Select a region of your screen and inspect it locally before deciding what to do next.

> **Development status:** early prototype. The website type-checks and builds in GitHub Actions. The Tauri app now has a global shortcut, tray controls, a selection overlay, and a local still-image capture path. The Windows application has not yet been manually tested on a user's machine or published as a release.

## Implemented foundation
- React + TypeScript + Vite website.
- Tauri 2 + Rust desktop application shell.
- Windows global shortcut registration: `Ctrl + Shift + Space`.
- System-tray menu actions to open the app, start region selection, or quit.
- Transparent, always-on-top selection window with drag rectangle and Escape/cancel controls.
- Native still-image capture of the selected region using XCap.
- Local PNG preview returned to the app; no automatic upload or cloud storage.
- Optional English OCR using Tesseract.js, with editable extracted text, copy, and user-triggered Google text-search handoff.
- User-triggered PNG export of the selected local capture.
- Opt-in OpenAI vision analysis for a selected capture, with the API key stored through Windows Credential Manager and an explicit per-capture consent checkbox.
- GitHub Actions checks for the website and Windows desktop build.

## Current capture limitations
- The current selection window targets the primary display. Multi-monitor targeting and per-monitor DPI mapping are not yet implemented.
- Capture uses the primary monitor's scale factor and clamps coordinates to its bounds.
- The capture overlay is hidden before the still image is taken so it is not included in the screenshot.
- Protected or OS-blocked surfaces are not bypassed. Capture can fail where Windows or an application blocks it.
- OCR currently supports English in the interface. Tesseract.js downloads its WebAssembly engine and language data on first use; the selected screenshot itself is processed locally and is not uploaded.
- OCR language packs for Afaan Oromo and Amharic, image annotation, clipboard image support, AI processing, and direct visual-search integration are not implemented yet.

## Planned capabilities
- Multi-monitor selection and DPI-aware coordinate mapping.
- Crop/resize, annotation, and clipboard image controls.
- OCR and editable extracted text.
- Supported user-mediated visual-search handoff and expanded web search tools.
- AI vision explanations and question prompts (initial integration; follow-up conversation history is still planned).
- Explicit-save local history; optional cloud sync only with consent.
- English, Afaan Oromo and Amharic localization.

## Development
See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) for prerequisites and commands.

## Privacy and security
- No continuous screen recording, keylogging, or covert monitoring.
- A capture begins only after the user invokes Clarity Lens and selects a region.
- Captures remain in the local app session unless the user later chooses an export or external action.
- Do not bypass protected surfaces or exam/proctoring controls.
- Never place provider secrets in frontend code, Git history, or installers.
- The current Windows OpenAI integration stores the user's key in Windows Credential Manager and sends an image only after the user checks the consent box and presses Analyze. Requests use the Responses API with store=false.
- Optional cloud history must remain opt-in and protected by row-level security.

See [docs/SECURITY.md](docs/SECURITY.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## License
No license has been selected yet. All rights reserved until a license file is added.
