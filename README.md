# Clarity Lens

Privacy-first desktop visual search and AI explanation workspace for Windows 10 and 11.

**Status: early development scaffold.** Native screen capture, OCR, visual search, AI provider integration, account sync, and installers are not implemented yet.

## Principles
- User-initiated capture only; no continuous recording or covert monitoring.
- Screenshots stay local unless the user explicitly chooses to share them.
- No API secrets in frontend bundles, source control, or installers.
- Use documented APIs and user-mediated visual-search workflows.
- Never bypass protected surfaces or exam/proctoring controls.

## Planned stack
- Desktop: Tauri 2, Rust, React, TypeScript.
- Website: React, TypeScript, Vite.
- Optional cloud: Supabase Auth/Postgres/Edge Functions with row-level security.

## Planned features
- Global shortcut and tray activation.
- DPI-aware region selection overlay with cancel/recapture.
- Still-image preview, crop, annotation, export and clipboard.
- OCR, text search, supported visual-search handoff, and AI vision explanations.
- Explicit-save local history; optional cloud sync.
- English, Afaan Oromo and Amharic localization.

## Development
Requires Node.js 20+, Rust stable, and Tauri's Windows prerequisites.

The first implementation milestone will add the website and desktop shell. Native capture and AI features will be delivered and tested in later milestones.

## Security
See [docs/SECURITY.md](docs/SECURITY.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## License
No license has been selected. All rights reserved until a license file is added.
