# Eitaa Client (Unofficial Privacy-First Desktop App)

Unofficial desktop client for **Eitaa** (`eitaa.com`) built in **Rust + Tauri v2** implementing Eitaa's binary **TL / `eitaaObject`** protocol over HTTPS DC endpoints (`armita.eitaa.com`, `hosna.eitaa.com`, `majid.eitaa.com`, etc.) plus Eitaayar channel management, with a 3-column Eitaa-styled UI and zero telemetry.

## Privacy & Telemetry Blocking
- **Strict Host Allowlist:** Only `*.eitaa.com`, `*.eitaa.ir`, and `eitaayar.ir` (excluding telemetry subdomains) are permitted.
- **Blocked Telemetry & Trackers:** Blocks `etrack.eitaa.com` (Sentry), `plausible.eitaa.com` (Plausible analytics), and TL telemetry RPCs (`crashReport`, `statAd`, `statReportAdActionPerformed`, `adsGetAdsPack`).
- **Ghost Mode & Anti-Fingerprinting:** Anonymizes IMEI tokens and suppresses `readHistory`, `setTyping`, and `updateStatus`.

## Build & Run
```bash
npm install
npm run build
cd src-tauri && cargo test
cargo build --release
```
