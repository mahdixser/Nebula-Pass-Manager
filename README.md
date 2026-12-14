# Nebula Pass Manager

**Coded by XSERGOD** · MIT License · Windows desktop app

A secure, fully offline password manager built with Rust (Tauri v2) and Vue 3.
It keeps your credentials in a local encrypted vault, includes a built‑in 2FA
authenticator, and writes encrypted backups that you can move between your own
devices.

No network. No accounts. No telemetry. Your secrets never leave your machine
except as an encrypted `.nbkp` file that you choose to move.

---

## Features

### Security
- Unlock with a username + master password. The master key is derived from both
  via Argon2id and is never stored on disk.
- Field‑level AES‑256‑GCM encryption for every sensitive value (username,
  password, notes, TOTP secret, custom fields). Only non‑sensitive metadata
  (title, domain, category, timestamps) is plaintext, so search and sort work
  without decrypting the whole vault.
- Per‑field AAD binding: each ciphertext is bound to its row id and field name,
  so moving ciphertext between rows or fields is detected.
- Built‑in 2FA authenticator (RFC 6238 TOTP, SHA‑1, 30 s, 6 digits) with live
  codes and a countdown ring. Paste an `otpauth://` URI or a raw base32 secret.
- Password generator with a live strength meter.
- Encrypted backups, manual and automatic, portable across devices.
- Auto‑lock after inactivity (configurable).
- Copied secrets clear from the clipboard after 20 seconds.

### Interface
- Lightweight glassmorphism UI with smooth, GPU‑only transitions (transform and
  opacity). No background animation loops, so it stays responsive.
- Seven themes (Nebula, Aurora, Ocean, Ember, Rose, Graphite, Pearl) covering
  dark and light modes.
- Custom background image with overlay dim, background blur, and fit modes
  (Cover / Contain / Tile). Contain is the default so the whole image is always
  visible.
- Adaptive color harmony: the accent color is derived from your background image
  automatically. You can still switch themes while harmony is on, and a manually
  picked accent always takes priority.
- Adjustable glass blur, corner radius, starfield density, and motion level
  (Full / Reduced / Off).

### Data
- Entries: logins, cards, secure notes, identities, and 2FA records. Passwords
  are optional per entry.
- Domains to group entries by website or service.
- Search across title, domain, username and notes; sort by title, domain,
  category, date, and favorite.
- Backups stored under `%APPDATA%\.nebulapass\backups\` on Windows.

---

## ✨ Showcase

Explore **Nebula Pass Manager** through its interface and features. Built with a modern glassmorphism design, customizable themes, and a clean desktop experience.

### 🔐 Unlock Screen

Choose between a clean unlock experience or a personalized background.

| Default Unlock | Custom Background |
|:---:|:---:|
| ![Unlock](docs/screenshots/unlock.png) | ![Unlock with Background](docs/screenshots/unlock-with-background.png) |

### 🚀 Dashboard

Your vault at a glance. Quickly access your stored credentials and manage your digital identity.

![Dashboard](docs/screenshots/dashboard.png)

### 🔑 Password Vault

Manage all your logins, secure notes, cards, identities, and 2FA records in one encrypted vault.

![Vault](docs/screenshots/vault.png)

### 💾 Encrypted Backups

Create, restore, and manage encrypted backups. Keep your data portable while maintaining encryption.

![Backups](docs/screenshots/backups.png)

### 🎨 Personalization & Settings

Make Nebula Pass yours. Customize themes, backgrounds, accent colors, glass effects, motion, and security settings.

![Settings](docs/screenshots/settings.png)



---

## Download and install (Windows)

Two builds are provided:

1. **Installer** — `NebulaPass-Manager-Setup-1.1.0-x64.exe`
   Run it. It installs the app, places `WebView2Loader.dll` next to the
   executable, creates Start Menu and Desktop shortcuts, and silently installs
   the WebView2 runtime if your Windows does not already have it.

2. **Portable** — `NebulaPass-Manager-1.1.0-portable.zip`
   Extract it anywhere and run `Nebula Pass Manager.exe`. Keep
   `WebView2Loader.dll` in the same folder as the executable.

The app stores its data in `%APPDATA%\.nebulapass\`.

---

## Build from source

### Prerequisites (Windows)
- Rust (stable) from https://rustup.rs.
- Node.js 18+ and npm 9+.
- Microsoft Visual Studio C++ Build Tools (the "Desktop development with C++"
  workload).
- WebView2 Runtime (preinstalled on Windows 11; the installer bootstraps it on
  Windows 10).

### Steps
```powershell
git clone <this-repo>
cd nebula-pass
npm install
npm run tauri build
```
The first build compiles about 300 Rust crates and can take several minutes;
later builds are fast. Output:
- Installer: `src-tauri\target\release\bundle\nsis\Nebula Pass Manager_1.1.0_x64-setup.exe`
- Executable: `src-tauri\target\release\Nebula Pass Manager.exe`

For development with hot reload:
```powershell
npm install
npm run tauri dev
```

### Frontend only
```bash
npm install
npm run dev      # serves the Vue app at http://localhost:1420
npm run build    # static build into dist/
```

### Core library only (no WebView needed)
```bash
cargo check -p nebula-core
cargo test  -p nebula-core
```

---

## Using the app

### First launch
The app detects no vault and shows **Create vault**. Pick a username (at least
3 characters) and a master password (at least 6 characters; the meter helps you
pick a strong one). These two values encrypt everything on this device and are
required to unlock and to restore backups.

### Everyday use
- **Vault** → **Add password** to store a login, 2FA, note, card, or identity.
  Password is optional.
- Use the toolbar to search, sort, and filter by category or domain.
- Hover a row to copy username or password, toggle favorite, edit, or delete.
- **Domains** to group entries by site; the arrow opens the site in your browser.
- **Authenticator** shows live 2FA codes with a countdown ring.
- **Settings** to change theme, background, blur, password, auto‑lock, and the
  backup schedule.

### Backups and moving to another device
1. On machine A, open **Backups → Backup now** (or **Export to file** to choose a
   path). An encrypted `nebula-pass-YYYYMMDD-HHMMSS.nbkp` is written.
2. Copy that `.nbkp` file to machine B.
3. On machine B, open **Backups → Choose .nbkp file** and pick the file.
4. The app warns that the current vault will be wiped and asks for the source
   username and password (the ones in effect on machine A).
5. Confirm. The current data is destroyed and the backup's entries are loaded,
   re‑encrypted under machine B's own master key.

If you enter the wrong source username or password, AES‑GCM authentication
fails and nothing is wiped. The import is rejected and your current vault is
untouched.

### Personalization
- **Theme**: pick one of the seven themes. The theme controls the background,
  surfaces, and text colors.
- **Accent color**: pick a custom accent, or use the theme's accent. A custom
  accent always overrides adaptive harmony.
- **Background**: choose an image, then adjust overlay dim, background blur, and
  fit (Contain shows the whole image; Cover fills the screen and crops; Tile
  repeats the image).
- **Adaptive harmony**: when on and a background is set, the accent color is
  derived from the image. Switching themes still works; only the accent follows
  the image.
- **Glass blur**: controls the blur on cards and glass surfaces. Lower values
  reduce GPU load on slower machines.
- **Motion**: Full, Reduced, or Off.

---

## Data on disk

```
%APPDATA%\.nebulapass\
├── config.json     # vault_salt, Argon2id params, verifier blob — no secrets
├── vault.db        # SQLite; encrypted columns for sensitive fields
├── settings.json   # backup schedule, auto-lock, retention
└── backups/        # *.nbkp encrypted backups
```

---

## Security architecture

| Concern | Mechanism |
| --- | --- |
| Master key derivation | Argon2id, 256 MiB / 3 iterations / 4 lanes, salt = vault_salt + username |
| Field encryption | AES‑256‑GCM, per‑field random 96‑bit nonce |
| Integrity | AAD = row_id + field_name bound into every ciphertext |
| Credential verification | Decrypt a verifier blob; no password hash is stored |
| Secrets at rest | Only ciphertext in vault.db; config holds salt + KDF params + verifier |
| Master key lifetime | In‑process memory only, zeroized on drop; cleared on lock |
| Backup encryption | AES‑256‑GCM under the master key; header stores salt + KDF |
| TOTP | Local HMAC‑SHA‑1; no network |

The cryptography and storage live in the `nebula-core` library crate
(`crates/nebula-core`), decoupled from the Tauri shell, so it can be tested
independently with `cargo test -p nebula-core`.

---

## Project layout

```
nebula-pass/
├── Cargo.toml                 # workspace root
├── package.json               # Vue + Vite frontend
├── vite.config.js
├── index.html
├── README.md
├── LICENSE
├── docs/screenshots/          # app screenshots
├── src/                       # Vue 3 frontend
│   ├── App.vue                # shell: sidebar nav + view switching
│   ├── main.js
│   ├── api.js                 # invoke() wrappers for every Tauri command
│   ├── store.js               # reactive global state + toasts
│   ├── style.css              # theme and component styles
│   ├── personalize.js         # themes, accent, background, harmony
│   ├── components/Starfield.vue
│   └── views/                 # Unlock, Dashboard, Vault, EntryEditor,
│                              # Domains, Authenticator, Backups, Settings
├── crates/nebula-core/        # security and storage library
│   └── src/{lib,crypto,auth,db,backup,totp,scheduler,models,path,error}.rs
└── src-tauri/                 # Tauri v2 desktop shell
    ├── Cargo.toml
    ├── tauri.conf.json
    ├── build.rs
    ├── capabilities/default.json
    ├── icons/                 # app icons
    ├── WebView2Loader.dll     # required next to the exe at runtime
    └── src/{main.rs, lib.rs}  # Tauri commands wiring core to frontend
```

---

## License

MIT License. See [LICENSE](LICENSE).

Copyright (c) 2026 XSERGOD.

---

## Support

If you find a problem, open a ticket in Discord:
**https://discord.gg/7xFkMg6apF**
