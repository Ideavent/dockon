<p align="center">
  <img src="apps/desktop/public/dockon-logo.svg" alt="Dockon" width="260" />
</p>

<p align="center">
  <strong>English</strong> | <a href="README.tr.md">Türkçe</a>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT License" /></a>
  <a href="https://github.com/Ideavent/dockon/releases"><img src="https://img.shields.io/github/v/release/Ideavent/dockon" alt="Latest Release" /></a>
  <a href="https://github.com/Ideavent/dockon/actions/workflows/ci.yml"><img src="https://github.com/Ideavent/dockon/actions/workflows/ci.yml/badge.svg" alt="CI Status" /></a>
  <img src="https://img.shields.io/badge/stack-Rust%20%2B%20Tauri%202-orange.svg" alt="Stack: Rust + Tauri 2" />
  <img src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS-informational.svg" alt="Platforms: Windows | macOS" />
</p>

<p align="center">
  <strong>Free, MIT-licensed, zero-Docker, per-project native local development runtime &amp; service manager for Windows and macOS.</strong><br />
  Run side-by-side web servers, languages, databases, caches, local mail, and <code>.test</code> HTTPS domains natively — without container VM overhead or global <code>PATH</code> pollution.
</p>

---

## Why Dockon?

Modern local development often forces a trade-off between heavyweight container VMs that consume gigabytes of RAM or fragile global toolchain installs that conflict across projects.

**Dockon** (built by [Ideavent](https://ideavent.tr/) in Rust and Tauri 2) takes a native-first approach:

- **Zero Docker required** — projects run as native local processes managed via Windows Job Objects and Unix process groups, with fast startup and minimal memory footprint. (An optional Docker/Podman container provider is also available when you need container workloads.)
- **Zero global `PATH` pollution** — runtimes and SDKs install side-by-side into isolated per-user directories and bind explicitly per project. Installing a new version never breaks or switches an existing project.
- **Per-project isolation** — each project gets its own runtime version, web server, database data directory, credentials, local domain, mail capture, and scoped tasks.

---

## Features

### Web Servers
- **Apache, Nginx, Caddy, and PHP built-in server** — bundled in desktop installers and configurable per project.
- **Live web server switching** — switch frontends for dynamic-port static and PHP-FastCGI sites with staged readiness checks and automatic rollback on failure.

### Side-by-Side Runtimes & SDKs
- **Managed, checksum-verified installs** — side-by-side **PHP** (+ **Composer**), **Node.js**, **Python**, **Go**, **.NET SDK**, **Java (Eclipse Temurin JDK)**, **Android SDK** command-line tools, and **Flutter SDK**.
- **Explicit system runtime opt-in** — bind an existing system executable (including **Rust / Cargo**, Apache, or Nginx) without silent auto-discovery.
- **Offline catalog caching & update detection** — tracks stable upstream releases and re-verifies stored executable digests on startup.

### Databases & Snapshots
- **Isolated per-project native databases** — bundled native **PostgreSQL** (`17.12`, SCRAM-SHA-256) and **MySQL** (`8.4.13`) on Windows with per-project data directories and auto-generated credentials stored in the private user data directory.
- **Verified SQL snapshots & non-destructive restore** — take `pg_dump` / `mysqldump` snapshots (up to 8 MiB) verified with SHA-256 sidecar digests and restore them as a new database in the same project or another running project on the same engine without overwriting original databases.
- **Optional container provider** — run auxiliary or application services via Docker or Podman with digest-pinned images (`@sha256:...`), ownership labels, loopback-only published ports, and isolated networks/volumes.

### Caches & Local Email
- **Portable native caches** — verified portable Windows x64 builds of **Redis** (loopback, AOF, protected mode) and **Memcached** (loopback, UDP disabled) started alongside your project.
- **Bundled Mailpit** — per-project local SMTP capture on port 25 (`mail.<domain>`), HTTP API (`http://mail.<domain>/api/v1/`), and local web inbox (`http://webmail.<domain>`).

### Local `.test` Domains & HTTPS
- **Loopback-only Caddy reverse proxy** — binds strictly to loopback with the admin API, config autosave, and automatic trust disabled.
- **Custom suffixes & automatic collision fallback** — defaults to `.test` (editable globally or per project) and automatically picks an available hostname if occupied.
- **Scoped OS hosts helper** — previews exact changes with a one-use approval token, edits only a UUID-marked block in the OS hosts file, creates timestamped backups, and safely comments out conflicting Laragon loopback records on Windows.
- **Local HTTPS** — per-project TLS powered by Caddy's private internal CA, with explicit current-user Windows `ROOT` store trust management.

### Presets, Templates & Developer Workflows
- **Shareable `dockon.json` presets** — save, export, import, or auto-detect repository presets carrying runtime/SDK labels, task shortcuts, mail, database, and SSL settings (passwords and machine-specific paths are automatically stripped).
- **Framework templates** — scaffold new projects with published stable releases:
  - **PHP**: Laravel, Symfony, CodeIgniter 4, CakePHP
  - **Node.js / Vite**: React, Vue, Svelte
  - **Python**: Django, Flask
  - **Java**: Spring Boot
  - **Flutter**: Android + Web targets
- **Safe Git HTTPS import** — clone repositories over HTTPS only (isolated git config, no submodule recursion) with automatic launch profile, lockfile, and version hint detection.
- **Project tasks & health checks** — run scoped dependency installs, tests, Laravel queue workers, Vite dev servers, or Flutter web/Android/AVD workflows that stop with the project; diagnose missing toolchains, PHP extensions (`ext-*`), and dependencies.
- **Diagnostics & advisories** — privacy-safe aggregate diagnostic reports, explicit public-package vulnerability lookups via [OSV](https://osv.dev/) (npm, PyPI, crates.io, Go, Packagist, NuGet), and a bilingual **English / Turkish** UI.
- **Desktop ergonomics** — tray controls, configurable window close behavior, Windows & macOS launch-at-sign-in, reduced motion, and a Windows project PowerShell terminal pre-loaded with project-scoped `PATH`, `composer`, and `sdkmanager` helpers.

---

## Screenshots & Demo

### Projects Dashboard
![Dockon Projects Dashboard](docs/screenshots/dashboard.png)

| New Project Wizard | Versions & Services |
| --- | --- |
| ![Dockon Project Wizard](docs/screenshots/project-wizard.png) | ![Dockon Runtime & Service Manager](docs/screenshots/runtimes.png) |

### Local `.test` Domains, HTTPS & Mailpit
![Dockon Local Domains and HTTPS](docs/screenshots/router-https.png)

### Walkthrough Demo
![Dockon Walkthrough Demo](docs/screenshots/demo.gif)

<sub>Capture and refresh guidelines are documented in [`docs/screenshots/README.md`](docs/screenshots/README.md).</sub>

---

## Quick Start (End Users)

The first public release is **`v0.1.13`**. Download installers directly from [GitHub Releases](https://github.com/Ideavent/dockon/releases).

### Windows (x64)
1. Download the NSIS installer (`Dockon_<version>_x64-setup.exe`) and its `.sha256` checksum from [GitHub Releases](https://github.com/Ideavent/dockon/releases).
2. *(Optional)* Verify the checksum in PowerShell:
   ```powershell
   Get-FileHash .\Dockon_0.1.13_x64-setup.exe -Algorithm SHA256
   ```
3. Run the installer. It installs application binaries to `C:\dockon`, creates your workspace folder at `C:\dockon\www` (preserved during uninstall), and bundles PHP/PHP-CGI, Apache, Nginx, Node.js/npm, and the Visual C++ runtime.
4. Launch **Dockon**, drop an existing folder into `C:\dockon\www` or click **`+`** to scaffold a new project, choose your runtime/database/mail options, and click **Start**.

> **Windows SmartScreen note:** Windows installers are currently unsigned development/community builds. Windows SmartScreen may display a prompt on first launch; verify the release `.sha256` file before proceeding. Always choose **Stop services and quit** from the system tray before upgrading or uninstalling.

### macOS (Apple Silicon `arm64` & Intel `x64`)
1. Download the `.dmg` matching your Mac architecture (`aarch64` / `x64`) from [GitHub Releases](https://github.com/Ideavent/dockon/releases).
2. Open the `.dmg` and drag **Dockon** to your **Applications** folder.
3. Bundled PHP, Apache, Nginx, Node.js/npm, and Caddy are ready to select under **Settings → Versions and services** and in the project wizard.

### Package Managers *(Coming Soon)*
Winget (`winget install Ideavent.Dockon`) and Homebrew Cask (`brew install --cask dockon`) packages will be published after the initial public release.

---

## Build from Source (Developers)

### Prerequisites
- **Rust** (stable toolchain with `rustfmt` and `clippy`)
- **Node.js** 24+ and **pnpm** `11.25.0`
- Official [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS

> **Windows vendored toolchain tip:** If you use a local toolchain under `.tools/`, load it into your PowerShell session first with:
> ```powershell
> . .\scripts\Enter-Dev.ps1
> ```

### Install, Build & Test

```bash
# Install frontend workspace dependencies
pnpm install --frozen-lockfile

# Typecheck and build the desktop frontend
pnpm build

# Build all Rust workspace crates (--workspace is required because default-members only covers daemon + example)
cargo build --workspace

# Run Rust formatting, lint, and unit tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### Run the Desktop App in Dev Mode

```bash
pnpm desktop
```

### Integration & Smoke Tests

Smoke tests run against isolated temporary data directories and never mutate your system hosts file or global `PATH`:

```bash
node scripts/smoke.mjs          # IPC auth, persistence, two-project isolation, readiness & cleanup
node scripts/project-smoke.mjs  # Language profile detection & project lifecycle
node scripts/runtime-smoke.mjs  # Official Node LTS download, digest check & offline catalog recovery
node scripts/router-smoke.mjs   # Caddy loopback HTTP/HTTPS, approval tokens & rollback
```

Browser/WebView2 smoke checks (`node scripts/ui-smoke.mjs`, `node scripts/desktop-smoke.mjs`) expect the Vite dev server (`pnpm dev`). Set `DOCKON_EXTENDED_RUNTIMES=1` when running `runtime-smoke.mjs` to also verify PHP, .NET, Go, and Caddy downloads.

### Packaging Local Installers
- **Windows x64 NSIS**: Run `./scripts/Build-WindowsInstaller.ps1` from PowerShell. Output lands in `target/x86_64-pc-windows-msvc/release/bundle/nsis/`.
- **macOS DMG** (requires Homebrew & Xcode Command Line Tools):
  ```bash
  APPLE_SIGNING_IDENTITY=- bash scripts/build-macos-installer.sh
  ```
  Output lands in `target/<target>/release/bundle/dmg/`.

---

## Architecture & Security

Dockon separates desktop presentation from local service orchestration across a modular Rust workspace and a Tauri 2 frontend:

- **Desktop UI (`apps/desktop`)**: React, TypeScript, Vite, Tailwind CSS, TanStack Query, and Tauri 2 (`apps/desktop/src-tauri`).
- **Rust Workspace (`crates/`)**:
  - `dockon-core` — domain models, manifests, presets, and validation
  - `dockon-ipc` — local-only framed IPC over Windows Named Pipes (`reject_remote_clients`) or private Unix sockets with per-launch rotating UUID bearer tokens (no TCP RPC)
  - `dockon-persistence` — SQLite (SQLx) desired-state and operation storage
  - `dockon-provider-native` & `dockon-provider-container` — Windows Job Objects, Unix `dockon-runner` process groups, and optional Docker/Podman CLI adapters
  - `dockon-runtime-manager` — HTTPS allowlisted runtime downloads (25-host allowlist, SHA-256/SHA-512 verification, safe archive extraction, startup digest re-verification), SDK tools, templates, and profile detection
  - `dockon-router` — loopback-only Caddy config generation, preview/approval tokens, scoped `dockon-hosts-helper`, and Windows current-user CA trust
  - `dockon-orchestrator` & `dockon-daemon` — lifecycle orchestration, native databases/snapshots, caches, Mailpit SMTP forwarding, tasks, diagnostics, OSV advisories, and `dockonctl`

> **Download verification disclosure:** Managed runtime downloads enforce strict HTTPS allowlists, archive traversal/size protections, and SHA-256/SHA-512 checksum verification. Cryptographic publisher signature verification (GPG / Authenticode) is not yet implemented and is explicitly disclosed in the UI.

### Documentation & Policies
- **Architecture Decision Records**: [`docs/adr/`](docs/adr/) ([0001 Foundation](docs/adr/0001-foundation.md), [0002 Hybrid Execution](docs/adr/0002-hybrid-execution.md), [0003 AI Provider Boundary](docs/adr/0003-ai-provider-boundary.md), [0004 Runtime Binding](docs/adr/0004-runtime-binding.md), [0005 Local Routing](docs/adr/0005-local-routing.md))
- **Specs & Status**: [Web Server Boundary](docs/web-server-boundary.md) · [Compatibility Matrix](docs/compatibility-matrix.md) · [Development Progress](docs/progress.md)
- **Community & Governance**: [Security Policy](SECURITY.md) · [Contributing Guide](CONTRIBUTING.md) · [Code of Conduct](CODE_OF_CONDUCT.md) · [Changelog](CHANGELOG.md)

---

## Roadmap

Planned improvements tracked for upcoming releases:

- [ ] Apache `.htaccess` rule execution support for PHP/static sites
- [ ] Automated local CA trust adapters for macOS and Linux
- [ ] Code-signed Windows installer binaries
- [ ] Winget and Homebrew Cask publication following the first public release
- [ ] Linux desktop packaging (`.deb` / `.AppImage`) and XDG autostart support
- [ ] Scoped project terminal launchers for macOS and Linux
- [ ] Expanded framework templates and publisher cryptographic signature verification (GPG / Authenticode)

---

## Contributing & Contact

Contributions of bug reports, feature proposals, code, tests, and documentation are welcome! Please read the [Contributing Guide](CONTRIBUTING.md) and [Code of Conduct](CODE_OF_CONDUCT.md) before opening an [issue](https://github.com/Ideavent/dockon/issues) or [pull request](https://github.com/Ideavent/dockon/pulls).

- **Security vulnerabilities**: Please follow our private reporting process in [`SECURITY.md`](SECURITY.md).
- **Questions & feedback**: Reach out at [alpay@ideavent.tr](mailto:alpay@ideavent.tr).

---

## License

Dockon source code is licensed under the [MIT License](LICENSE) (`Copyright (c) 2026 Ideavent`). Bundled and downloaded third-party runtimes and tools remain subject to their respective upstream licenses.
