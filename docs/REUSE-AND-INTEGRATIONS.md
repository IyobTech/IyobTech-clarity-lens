# Upstream components and reuse notes

Reviewed: 2026-12-06

Clarity Lens uses maintained upstream components rather than copying unreviewed screen-monitoring or exam-evasion code.

## Global keyboard shortcut

- Implementation used: [Tauri global-shortcut plugin documentation](https://tauri.app/plugin/global-shortcut/).
- Upstream project: [tauri-apps/plugins-workspace](https://github.com/tauri-apps/plugins-workspace).
- Why: the supported Tauri 2 plugin exposes explicit registration and unregistration APIs and requires permissions to be declared in the app capability file.
- Current integration: the desktop app registers Ctrl+Shift+Space to open the visible selection overlay. The handler is unregistered when the frontend component unmounts.
- Reference example: [0xLightDev/0x-tauri-app-template — global shortcut guide](https://github.com/0xLightDev/0x-tauri-app-template/blob/main/docs/GLOBAL_SHORTCUT.md). This is a learning reference only; Clarity Lens does not copy its code.

## Capture and OCR

- XCap provides still-image monitor capture; Clarity Lens uses it only after the user invokes selection and confirms a region.
- Tesseract.js performs local OCR after the user chooses the OCR action.
- No continuous recording, hidden capture, protected-surface bypass, SEB process manipulation, or screen-recording evasion is included.

## Reuse policy

Before adopting any additional external repository code:
1. Inspect the exact files and their current upstream version.
2. Read the repository license and all relevant third-party notices.
3. Confirm compatibility with Tauri 2, Rust versions, Windows 10/11, and the project's privacy model.
4. Prefer maintained official APIs and packages over copying implementation code.
5. Record attribution and license obligations in the repository.

A public repository is not automatically open-licensed. Do not copy code unless its license permits the intended reuse.