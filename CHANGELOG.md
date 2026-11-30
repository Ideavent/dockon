# Changelog

All notable changes to **Dockon** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.13] - 2026-11-30

**First Public Open-Source Release** (`v0.1.13`). Version `0.1.13` is retained to preserve SemVer continuity with prior internal `0.1.11`–`0.1.13` installer builds.

### Added

- **Modular Rust + Tauri 2 Architecture**: 9-crate Rust workspace (`core`, `ipc`, `persistence`, `provider-native`, `provider-container`, `runtime-manager`, `router`, `orchestrator`, `daemon`) paired with a Tauri 2 + React 19 + TypeScript desktop application (`apps/desktop`).
- **Multi-Engine Web Servers with Live Switching**: Managed Apache, Nginx, Caddy, and PHP built-in server support with live frontend switching for dynamic-port static and PHP-FastCGI projects, staged readiness checks, and automatic rollback.
- **Side-by-Side Runtimes & SDKs (No Global `PATH` Mutation)**:
  - Managed downloads for Node.js, PHP / PHP-CGI (+ Composer), Python (`python-build-standalone`), Go, .NET SDK, Java (Eclipse Temurin JDK), Android SDK command-line tools, Flutter SDK, and Caddy.
  - Explicit system executable opt-in for any supported runtime (including Rust/Cargo).
  - Offline catalog caching and stable update detection.
- **Isolated Native Databases & SQL Snapshots**:
  - Bundled native per-project PostgreSQL (`17.12`, SCRAM-SHA-256) and MySQL (`8.4.13`) with isolated data directories and random per-project credentials stored in the private daemon data directory.
  - SHA-256 verified SQL snapshots (`pg_dump` / `mysqldump`, up to 8 MiB) with non-destructive restore into a new database in the same or another running project of the same engine.
  - Optional Docker/Podman container provider (`crates/provider-container`) with digest-pinned images (`@sha256:...`), ownership labels, and isolated networks/volumes.
- **Caches & Local Email**:
  - Portable Windows x64 Redis (`8.10.3`, `8.8.3`, loopback + AOF + protected mode) and Memcached (`1.6.45`, loopback, UDP disabled).
  - Bundled Mailpit (`1.33.1`) with deterministic per-project loopback SMTP forwarding on port 25 and automatic `mail.<domain>` / `webmail.<domain>` routing.
- **Local `.test` Domains & Internal HTTPS**:
  - Loopback-only Caddy reverse proxy with configurable suffix (default `.test`), collision fallback, and per-project HTTPS toggle using Caddy's private internal CA.
  - Scoped `dockon-hosts-helper` for OS hosts management and Windows current-user `ROOT` CA trust integration.
- **Project Workflows, Templates & Presets**:
  - Built-in framework templates: Laravel, Symfony, CodeIgniter 4, CakePHP, React, Vue, Svelte, Django, Flask, Spring Boot, and Flutter (Android + Web).
  - Isolated HTTPS-only Git repository import.
  - Managed project tasks (dependency install, tests, Laravel queue worker, Vite/Node dev server, Flutter web/Android/AVD) automatically stopped with the project.
  - Project health checks (`composer.json` `ext-*` via `php -m`, `vendor`/`node_modules`, Flutter JDK >= 17 & `ANDROID_HOME`).
  - Portable shareable presets (`dockon.json`) with capture, save, import, and export that strip secrets and machine-specific paths.
- **Diagnostics, Advisories & Desktop Experience**:
  - Privacy-safe aggregate Diagnostics JSON export, explicit OSV vulnerability lookup (`api.osv.dev` for npm/PyPI/crates.io/Go/Packagist/NuGet), and opt-in AI Guardian adapter.
  - Bilingual English/Turkish UI, system tray integration, configurable close behavior (`ask`/`minimize`/`quit`), Windows/macOS launch-at-sign-in, reduced motion mode, and Windows project PowerShell terminal with scoped `PATH`.
- **Open-Source Community & Governance Files**: Added `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `CHANGELOG.md`, GitHub issue forms, and pull request template.

### Security

- Local-only daemon IPC over Windows Named Pipes (`reject_remote_clients(true)`) and Unix domain sockets authenticated with per-launch UUID bearer tokens and bounded by a 1 MiB JSON-line frame limit.
- Private daemon data directory permissions (`0700` on Unix; `icacls` current-user SID ACLs on Windows) and process isolation via Windows Job Objects (`KILL_ON_JOB_CLOSE`) and Unix process groups (`dockon-runner`).
- Scoped `dockon-hosts-helper` editing only a UUID-marked hosts block with symlink rejection, pre-flight SHA-256 verification, timestamped backups, single-use 300s expiring tokens, and explicit OS elevation (`runas` / `osascript` / `pkexec`).
- HTTPS-only 25-host download allowlist, SHA-256/SHA-512 checksum verification, hardened zip/tar extraction (blocking path traversal, Windows reserved names, Windows symlinks, and zip bombs > 4 GiB / > 100k files), and startup executable SHA-256 re-verification.
- Strict Tauri Content Security Policy (`default-src 'self'`).

### Packaging

- **Windows x64 NSIS Installer**: Bundles the native web/database/mail stack and SHA-256 verified `VC_redist.x64.exe`, locks `C:\dockon` ACLs, creates user-writable `C:\dockon\www`, and preserves user data on uninstall.
- **macOS `arm64` & `x64` DMG Installers**: Bundles native sidecar runtimes (`php`, `php-cgi`, `httpd`, `nginx`, `node`, `caddy`) with JIT runtime entitlements and supports Apple Developer ID signing and notarization.
- **Cross-Platform CI**: Automated build, `rustfmt`, `clippy -D warnings`, workspace unit tests, smoke tests, and installer verification across Windows, macOS, and Linux.

[Unreleased]: https://github.com/Ideavent/dockon/compare/v0.1.13...HEAD
[0.1.13]: https://github.com/Ideavent/dockon/releases/tag/v0.1.13
