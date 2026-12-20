# AGENTS.md

Handy Cloud is a cloud-only fork of Handy (Tauri 2 + React/TypeScript). There
is no local speech model: recordings are encoded as 16 kHz mono WAV and sent to
the selected provider.

## Commands

```bash
bun install
bun run tauri dev
bun run build
bun run lint
bun run check:translations
bun run format:check
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

## Architecture

- `src-tauri/src/managers/cloud_transcription.rs` — provider HTTP clients,
  chunking and text cleanup.
- `src-tauri/src/managers/audio.rs` — microphone capture and WAV recording.
- `src-tauri/src/settings.rs` — persisted settings and built-in providers.
- `src-tauri/src/actions.rs` — shortcut → recording → cloud transcription →
  post-processing → paste pipeline.
- `src/components/cloud/CloudProviderForm.tsx` — shared provider/key/model form.
- `src/components/settings/cloud/CloudSettings.tsx` — Cloud settings page.
- `src/components/onboarding/screens/Provider.tsx` — first-run provider setup.

## Conventions

- All user-facing frontend text must use i18next keys from
  `src/i18n/locales/*/translation.json`; `bun run check:translations` enforces
  key parity across locales.
- Never log API keys. `SecretMap` redacts secrets in `Debug` output.
- Keep provider-specific request/response details inside
  `managers/cloud_transcription.rs`.
- Do not add local inference dependencies or model downloads back into the app.
- Preserve the existing design tokens and Tailwind classes in settings/onboarding
  components.
