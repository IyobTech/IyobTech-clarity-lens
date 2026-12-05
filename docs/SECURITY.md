# Security baseline

- No keylogging, hidden monitoring, stealth capture or automatic background uploads.
- Capture starts only after a visible user action.
- Provide preview, cancel and recapture.
- Do not bypass DRM, secure desktops, exam/proctoring software, protected video or OS capture protections.
- Never execute OCR or AI output as code or commands; sanitize rendered output.
- Never store provider secrets in source, frontend bundles, logs, analytics or installers.
- Cloud history is disabled by default and requires explicit consent.
- Apply retention limits, deletion controls, transport encryption and Supabase RLS before enabling sync.
- Review dependency licenses and update dependencies regularly.


## OpenAI vision integration
- API keys are stored with the Windows Credential Manager through the native keyring integration; they are not written to frontend local storage, .env files, logs, or repository files.
- A selected screenshot is sent to OpenAI only when the user explicitly checks the consent box and presses the Analyze button.
- Requests use the OpenAI Responses API with store=false. This setting does not replace the user's responsibility to review the provider's current data controls and policies.
- The user can remove the saved key from the AI panel. Never ask users to paste API keys into chat or commit them to Git.
- API use may incur charges. The user should review model availability, billing and provider data policies before enabling the feature.
