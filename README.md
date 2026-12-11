<p align="center">
  <strong>🇬🇧 English</strong> • <a href="README.fa.md"><strong>🇮🇷 فارسی (Persian)</strong></a>
</p>

# Eitaa Plus for Desktop (`v1.0.1`)

Privacy-first **Desktop** client (**Pure Rust `iced` GPU** + **Liquid Craft** desktop shell) powered by a zero-telemetry Rust core (`eitaa_plus_core`).

> [!IMPORTANT]
> **Disclaimer (Unofficial & Non-Affiliated):**
> **Eitaa Plus** is an independent, community-built, open-source client. It is **NOT affiliated with, endorsed by, sponsored by, or officially connected to Eitaa (Eitaa Messenger)** in any way. All product names, logos, and trademarks are the property of their respective owners. Use at your own discretion.

Looking for the **100% Native Kotlin Android** version? See the separate **eitaa-plus-android** repository (`Eitaa-Android`).

---

## Screenshots (Desktop & Mobile)

### Desktop Experience
![Eitaa Plus Desktop](docs/screenshots/desktop.png)

### Mobile Experience (Native Kotlin + Jetpack Compose & Privacy Hub)
| Chat & Living Canvas | Signal-Inspired Privacy Hub |
|:---:|:---:|
| ![Eitaa Plus Mobile](docs/screenshots/mobile.png) | ![Eitaa Plus Mobile Security](docs/screenshots/mobile-security.png) |



---

## What Makes Eitaa Plus Different from Official Eitaa?

| Feature | Eitaa Plus (`v1.0.1`) | Official Eitaa |
| :--- | :---: | :---: |
| **Built-in Telemetry & Ad Firewall** (blocks `etrack.eitaa.com`, `plausible.eitaa.com`, `crashReport`, `statAd`) | ✅ Local Rust allow-list firewall + live counter | ❌ Sends analytics, crash reports & ad telemetry |
| **Ghost Mode** (read without sending read receipts or typing) | ✅ One-tap toggle | ❌ Not available |
| **Anti-Delete Vault** (local archive of sender-deleted messages) | ✅ Built-in per-chat vault | ❌ Messages vanish permanently |
| **Automatic EXIF & GPS Metadata Stripper** | ✅ Strips camera/location data before upload | ❌ Not built-in |
| **OS-Level Screen Shield (`FLAG_SECURE`)** | ✅ Blocks screenshots & screen recording | ❌ Not configurable |
| **Streamer Mode & Boss Key Decoy Screen** | ✅ Instant blur + harmless notes decoy | ❌ Not available |
| **Anonymous Device Hash Rotation & Panic Wipe** | ✅ One-tap device hash rotation & instant wipe | ❌ Static device fingerprint |
| **Link Guard & UTM Tracker Stripper** | ✅ Strips `utm_*`/`fbclid` & flags Punycode phishing | ❌ Opens links directly |
| **Floating Eitaa Group Call PIP Bubble & Audio Tester** | ✅ Draggable magnetic-snap PIP bubble | ❌ Full-screen lock-in |
| **6 Native Themes, Custom Icon Switcher & GPU Living Wallpapers** | ✅ 6 skins, 6 icons, 4 animated GPU canvases | ❌ Limited built-in themes |
| **Interactive Saved Messages & Quick Notes** | ✅ Dedicated note composer & cross-chat bookmarks | ⚠️ Basic saved chat only |
| **Universal Adaptive Layout** | ✅ Phone, Foldable, Tablet two-pane & Desktop | ⚠️ Fixed layout |
| **Open-Source & Zero-WebView Native Engine** | ✅ Auditable Rust + Kotlin Compose / `iced` GPU | ❌ Closed-source |

---

## Build from Source (Desktop)

```bash
# Pure Rust GPU Desktop (Zero WebView, iced 0.13 / wgpu)
cd desktop-native
cargo build --release

# Or Tauri Desktop Shell (Liquid Craft UI)
npm install && npm run build
cd src-tauri && cargo build --release --features custom-protocol
```


## License

MIT License — see [LICENSE](LICENSE).
