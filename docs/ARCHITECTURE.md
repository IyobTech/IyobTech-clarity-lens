# Architecture

## Application surfaces
- Desktop: Tauri 2 shell, React/TypeScript UI, Rust-owned operating-system integration.
- Website: React/TypeScript product site, docs, privacy and verified release discovery.
- Optional backend: Supabase Auth/Postgres/Edge Functions for opt-in sync, settings, quotas and provider mediation.

## Trust boundaries
- Treat all UI arguments as untrusted and validate again in Rust.
- Screenshots are sensitive local content. Keep them local unless a user explicitly exports or submits them.
- Provider secrets never belong in Vite variables, frontend bundles, Git history or packaged resources.
- Cloud history must be opt-in, tenant-isolated, deletable and protected by row-level security.

## Planned capture flow
User invokes shortcut/tray -> visible selection overlay -> region selection -> preview -> user chooses OCR/search/AI/copy/save. Provide Escape and visible cancel. No continuous capture or attempts to defeat protected content.

## Provider integration
- Evaluate Tesseract.js and native OCR options.
- Use documented visual-search routes. Google Lens should be a user-mediated handoff unless a supported public API is available.
- Route shared AI credentials through a secure server integration. User-owned keys, if supported, belong in the OS credential manager.
- Validate model availability and enforce rate limits server-side.

## Accessibility
Keyboard navigation, visible focus, screen-reader labels, contrast and scalable text are requirements. Keep translations in locale resources for English, Afaan Oromo and Amharic.
