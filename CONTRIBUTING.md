# Contributing

Thanks for helping improve Clarity Lens.

## Before opening a pull request
1. Explain the user problem and expected behavior.
2. Keep capture and data sharing explicit and visible.
3. Do not add telemetry, background capture, keylogging, or provider secrets.
4. Check dependency licenses and document new permissions.
5. Run `npm run typecheck` and `npm run build` from the repository root.
6. For Rust/Tauri changes, run `npm run tauri:build` on Windows and describe the Windows version tested.

## Pull request checklist
- [ ] Keyboard-accessible and screen-reader-labelled controls
- [ ] Clear loading, error, cancel and empty states
- [ ] No secrets or personal screenshots committed
- [ ] Tests or reproducible manual test steps included
- [ ] Documentation and localization updated where needed
