# Building Handy Cloud

## Prerequisites

- Rust (stable)
- [Bun](https://bun.sh/)
- Tauri 2 system dependencies for your platform. On Linux: GTK 3, WebKitGTK
  4.1, ALSA, and the usual Tauri build tooling.

## Development

```bash
bun install
bun run tauri dev
```

## Checks

```bash
bun run build
bun run lint
bun run check:translations
bun run test:keyboard
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

## Production bundle

```bash
bun run tauri build
```

No speech model is downloaded or bundled. At runtime, configure a provider and
API key from the onboarding screen or the Cloud settings page.
