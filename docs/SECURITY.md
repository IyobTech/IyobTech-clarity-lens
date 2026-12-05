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


## Corner activation trigger and Google AI Mode
- On Windows, the global mouse hook checks only right-button-down events within a 32 × 32 pixel target at the upper-left corner. It does not log or retain other pointer positions, mouse buttons, keyboard input, screen content or application identity.
- Two right-clicks in that target within 500 ms open the visible selection overlay. The hook exists only to activate the user-requested selection flow; it does not capture the screen by itself.
- The user must drag a visible selection. Protected or OS-blocked content remains protected; Clarity Lens does not attempt to evade meeting recording, exam-browser, DRM or secure-desktop controls.
- Google AI Mode is opened in the user's browser. The user saves the local PNG and manually uploads it in Google's interface. Clarity Lens does not silently transmit the image to Google or automate Google's upload UI.
- Google AI Mode may be unavailable or have different features depending on account, region, language and browser.
