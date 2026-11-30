# Contributing to Dockon

Thank you for your interest in contributing to **Dockon**! Dockon is an MIT-licensed, zero-Docker, per-project native local development runtime and service manager built with Rust and Tauri 2. Contributions of all sizes—from bug reports and documentation fixes to new tests and platform improvements—are welcome.

Before participating, please read our [Code of Conduct](CODE_OF_CONDUCT.md).

> [!IMPORTANT]
> **Do not report security vulnerabilities in public issues or pull requests.** Follow our responsible disclosure process in [SECURITY.md](SECURITY.md) instead.

---

## Ways to Contribute

- **Report bugs**: Open a structured [Bug Report](https://github.com/Ideavent/dockon/issues/new?template=bug_report.yml) with reproduction steps and your privacy-safe Diagnostics JSON.
- **Suggest enhancements**: Share use cases and proposed workflows via a [Feature Request](https://github.com/Ideavent/dockon/issues/new?template=feature_request.yml).
- **Improve documentation**: Clarify setup steps, architecture decision records (`docs/adr/`), troubleshooting notes, or bilingual docs (`README.md` / `README.tr.md`).
- **Tackle starter issues**: Look for issues labeled [`good first issue`](https://github.com/Ideavent/dockon/labels/good%20first%20issue) or [`help wanted`](https://github.com/Ideavent/dockon/labels/help%20wanted).
- **Submit pull requests**: Fix bugs, expand unit/smoke test coverage, or improve Windows, macOS, and Linux parity.

---

## Prerequisites

To build and test Dockon from source, install the following tools:

- **Rust (stable toolchain)** with `rustfmt` and `clippy` components (`rustup component add rustfmt clippy`).
- **Node.js 24+**
- **pnpm 11.25.0** (matching `packageManager` in root `package.json`; e.g., `corepack enable` or `npm install -g pnpm@11.25.0`).
- **Git**

### Tauri 2 System Prerequisites

- **Windows**:
  - Visual Studio Build Tools with the **Desktop development with C++** (MSVC) workload.
  - Microsoft Edge WebView2 Runtime (pre-installed on Windows 10/11).
  - *Optional*: If your workspace uses a local vendored Rust toolchain under `.tools/`, load it in PowerShell with `. .\scripts\Enter-Dev.ps1`.
- **macOS**:
  - Xcode Command Line Tools (`xcode-select --install`).
- **Linux (Debian/Ubuntu)**:
  ```bash
  sudo apt-get update && sudo apt-get install -y \
    libwebkit2gtk-4.1-dev \
    build-essential \
    libssl-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev \
    patchelf
  ```

---

## Local Setup

1. Fork the repository on GitHub and clone your fork:
   ```bash
   git clone https://github.com/<your-username>/dockon.git
   cd dockon
   git remote add upstream https://github.com/Ideavent/dockon.git
   ```
2. Install frontend workspace dependencies:
   ```bash
   pnpm install --frozen-lockfile
   ```
3. Build the frontend and Rust workspace:
   ```bash
   pnpm build
   cargo build --workspace
   ```
   > **Note**: Root `Cargo.toml` sets `default-members = ["crates/daemon", "examples/hello-http"]`. Always pass `--workspace` when building, linting, or testing so all workspace crates and the Tauri app are included.
4. Run the desktop app in development mode:
   ```bash
   pnpm desktop
   ```
   Or start only the Vite frontend server on `127.0.0.1:1420`:
   ```bash
   pnpm dev
   ```

---

## Workspace Architecture

Dockon is organized as a Cargo workspace paired with a pnpm workspace for the desktop UI:

| Path | Responsibility |
| --- | --- |
| `apps/desktop` | Tauri 2 desktop shell (`src-tauri/`) and React 19 + TypeScript + Vite UI (`src/`), including tray controls, preferences, and scoped project terminal launcher. |
| `crates/core` | Shared domain types, project manifests, `dockon.json` presets, validation helpers, and deterministic loopback/SMTP utilities. |
| `crates/ipc` | Local-only IPC transport (Windows Named Pipe / Unix domain socket), per-launch UUID bearer token auth, and 1 MiB JSON-line framing. |
| `crates/persistence` | SQLite persistence layer and versioned schema migrations (`migrations/`). |
| `crates/provider-native` | Native OS process execution and lifecycle isolation (Windows Job Objects, Unix process groups). |
| `crates/provider-container` | Optional Docker/Podman container provider using digest-pinned images (`@sha256:...`), ownership labels, and isolated networks/volumes. |
| `crates/runtime-manager` | Side-by-side runtime/SDK catalog, allowlisted HTTPS downloads, SHA-256/SHA-512 verification, hardened archive extraction, project detection, framework templates, and web server profiles. |
| `crates/router` | Loopback-only Caddy reverse proxy rendering, local internal CA / Windows current-user trust store integration, and scoped `dockon-hosts-helper`. |
| `crates/orchestrator` | Multi-service orchestration, port allocation, native PostgreSQL/MySQL databases & SQL snapshots, portable Redis/Memcached caches, Mailpit SMTP forwarding, and project tasks. |
| `crates/daemon` | Background daemon (`dockond`), CLI tool (`dockonctl`), process runner (`dockon-runner`), workspace scanner, privacy-safe diagnostics, OSV advisory lookups, and AI Guardian boundary. |

Additional directories: `docs/` (specs & ADRs), `schemas/` (`project-manifest.schema.json`), `scripts/` (smoke tests & installer build/verification scripts), and `examples/hello-http/` (sample workload).

---

## Branch & Pull Request Workflow

1. Create a focused branch from an up-to-date `main`:
   ```bash
   git fetch upstream
   git checkout -b feat/short-description upstream/main
   ```
2. Keep pull requests focused on a single bug, feature, or refactor. Larger architectural changes should be discussed in an issue first.
3. Add or update unit tests (and smoke tests where relevant) for behavioral changes.
4. Update documentation (`README.md`, `docs/`, or `schemas/project-manifest.schema.json`) whenever user-facing behavior or manifest contracts change.
5. Run all verification checks locally before pushing.
6. Open a pull request against `Ideavent/dockon:main`, fill out the pull request template completely, and link any related issues (e.g., `Closes #123`).

---

## Verification Commands

Run these commands locally before opening a pull request. CI enforces these checks across Windows, macOS, and Linux:

### Rust Checks

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### Frontend Checks

```bash
pnpm typecheck
pnpm format:check
pnpm build
```

### End-to-End Smoke Tests

Build the workspace first (`cargo build --workspace`), then run the relevant Node.js smoke scripts:

```bash
node scripts/smoke.mjs
node scripts/project-smoke.mjs
node scripts/router-smoke.mjs
node scripts/runtime-smoke.mjs
```

Environment variables used in CI for extended smoke coverage:

- `DOCKON_TEST_PYTHON_COMMAND=python` and `DOCKON_TEST_RUST=1` when running `node scripts/project-smoke.mjs`.
- `DOCKON_WEB_RUNTIMES=1` (Windows) when running `node scripts/runtime-smoke.mjs` to exercise managed web server runtimes.

---

## Security & Design Boundaries

All contributions must preserve Dockon's core safety invariants:

1. **No global `PATH` mutation**: Managed runtimes, SDKs, and tools must remain scoped to individual projects, child processes, or project-scoped terminals. Never modify system or user global `PATH` variables.
2. **Loopback-only services**: Local reverse proxies, databases, caches, Mailpit, and daemon IPC must bind strictly to loopback (`127.0.0.1` / local IPC) without exposing unauthenticated listeners to the LAN.
3. **Scoped elevation**: The desktop app and daemon always run unprivileged. Privileged operations belong strictly to `dockon-hosts-helper`, which edits only its UUID-marked hosts block after pre-flight SHA-256 verification and explicit OS elevation prompts (`runas`, `osascript`, or `pkexec`).
4. **Verified downloads & safe extraction**: New runtime or tool downloads must use HTTPS against explicitly allowlisted official hosts (`crates/runtime-manager/src/transport.rs`), verify SHA-256 or SHA-512 checksums, and unpack exclusively through the hardened extractor (`crates/runtime-manager/src/archive.rs`).
5. **Privacy-safe diagnostics**: Diagnostic exports must remain aggregate and free of user file paths, project names, credentials, or raw logs.

For full details on Dockon's threat model and disclosure policy, see [SECURITY.md](SECURITY.md).
