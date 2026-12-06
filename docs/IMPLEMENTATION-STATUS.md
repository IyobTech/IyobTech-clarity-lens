# Implementation status and next milestones

Last reviewed: 2026-12-06

This document distinguishes repository evidence from planned work. A source file or CI workflow is not proof that a feature has been manually validated on a Windows device.

## Current verified-in-repository foundation

| Area | Evidence | Status |
|---|---|---|
| Frontend | `apps/web/src/App.tsx`, `SelectionOverlay.tsx`, Vite workspace | Present |
| Hostable website | Vite static frontend and responsive product pages/sections | Present; hosting deployment not yet verified |
| Download center | `apps/web/src/DownloadCenter.tsx` queries GitHub Releases and displays actual Windows installer assets only | Implemented; release asset availability depends on published releases |
| Native shell | Tauri 2 config and Rust entry point | Present |
| Tray | Rust tray menu in `src-tauri/src/lib.rs` | Present |
| Global shortcut | Official Tauri global-shortcut plugin; default Ctrl+Shift+Space registration in desktop UI | Implemented in source; runtime test pending |
| Corner gesture | Windows low-level mouse hook limited to upper-left 32 × 32 px target | Present in source |
| Region capture | XCap primary-monitor still capture | Present in source |\n| Selection editing | Draw, move, resize, explicit capture confirmation and cancel | Implemented in source; interaction testing pending |
| OCR | Tesseract.js English worker | Present in frontend |
| Google handoff | Google AI Mode link and manual PNG upload instructions | Present |
| OpenAI vision | Responses API request using user-owned key | Present in source |
| Secret storage | Windows Credential Manager via keyring | Present in source |
| CI | Ubuntu frontend checks and Windows Tauri build workflow | Configured |
| Release automation | Tag-triggered GitHub Release workflow | Configured, not evidence of a published release |

## Important implementation gaps

1. **Activation preferences:** replace the fixed corner target with user-configurable activation enable/disable, zone and timing preferences. The default global shortcut is now registered; add editable shortcut settings and tray controls. Ensure the mouse hook remains narrowly scoped and never collects general input.
2. **Selection UX:** drawing, moving and bottom-right resizing plus explicit confirmation are now implemented in source. Add four-corner/edge handles, optional aspect-ratio lock, useful size presets, keyboard navigation and automated interaction tests.
3. **Display support:** map coordinates correctly across all monitors and per-monitor DPI scaling. Test mixed-scale and negative-origin display layouts.
4. **Capture pipeline:** provide validated PNG/JPEG/WebP export, crop/resize, copy-to-clipboard and optional annotation. Continue to use still capture only after explicit user action.
5. **AI provider settings:** remove the hardcoded model identifier from the Rust request. Make model choice explicit/configurable, validate image and prompt sizes, handle provider errors safely, and retain the per-capture consent boundary. Never embed a shared provider key in the frontend or installer.
6. **OCR and localization:** add language selection and language-pack management for English, Afaan Oromo and Amharic. Clearly disclose first-run language asset downloads.
7. **Search workflows:** keep Google Lens/AI Mode as a documented user-mediated workflow unless Google provides a supported public integration. Do not scrape or automate account interactions.
8. **Results and history:** improve result rendering, follow-up UX, copy actions, explicit-save local history, and deletion. Do not persist screenshots by default.
9. **Website:** the Vite frontend is hostable as a static site, and a release-aware download center now discovers actual GitHub Release installer assets and shows Coming Soon when none exist. Still split the current product interface into dedicated product, features, how-it-works, documentation, privacy and settings pages, and verify a real hosting deployment.
10. **Backend:** add Supabase only when cloud authentication/sync is implemented. Enforce RLS, per-user ownership, deletion and opt-in upload; do not make cloud storage a prerequisite for local desktop use.
11. **Quality:** add Rust unit tests, frontend tests, dependency/license review, accessibility checks, Windows 10/11 installation tests, and documented manual test results.
12. **Release:** publish only after Windows build success, installer inspection, version consistency and a tested install/uninstall cycle.

## Acceptance gates

- **Gate A — Native capture:** overlay, selection manipulation, cancel, preview, multi-monitor and DPI tests pass.
- **Gate B — Intelligence:** local OCR, explicit-consent AI request, follow-up, search handoff and clipboard/export flows pass.
- **Gate C — Website:** every page and navigation action works; download links resolve to real release assets only.
- **Gate D — Security:** no hardcoded secrets, no covert monitoring, no protected-surface bypass, and no unapproved image upload.
- **Gate E — Release:** actual Windows 10 and Windows 11 installation tests are recorded before calling the app production-ready.

## What CI does not prove

A static website build and release-API check do not prove a successful production deployment or Windows installation. A green GitHub Actions run proves that the configured runner completed the workflow. It does not prove correct behavior on every user's hardware, successful Windows installation, multi-monitor correctness, OCR language quality, Google account availability, or successful use of a user's private OpenAI API key.
