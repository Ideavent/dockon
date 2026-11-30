# Security Policy

Dockon manages local developer runtimes, databases, reverse proxies, and scoped OS hosts entries. We take security boundaries seriously and appreciate responsible disclosure from security researchers and users.

## Supported Versions

| Version | Supported |
| --- | --- |
| `0.1.x` | :white_check_mark: Yes |
| `< 0.1.0` | :x: No |

Security fixes are released on the latest `0.1.x` minor/patch line.

---

## Reporting a Vulnerability

**Please do not report security vulnerabilities via public GitHub issues, discussions, or pull requests.**

Use one of the following private channels:

1. **GitHub Private Vulnerability Reporting (Preferred)**:
   Submit an advisory directly at [https://github.com/Ideavent/dockon/security/advisories/new](https://github.com/Ideavent/dockon/security/advisories/new).
2. **Email**:
   Send details to [alpay@ideavent.tr](mailto:alpay@ideavent.tr) with the subject prefix `[SECURITY] Dockon:`.

### What to Include

- Affected Dockon version, OS, and CPU architecture.
- Affected crate or component (e.g., `crates/router`, `crates/runtime-manager`, `crates/ipc`, `dockon-hosts-helper`, installer).
- Clear step-by-step reproduction instructions or a minimal proof of concept.
- Potential impact and any suggested remediation.

### Response Timeline

- **Acknowledgment**: Within **72 hours** of receiving your report.
- **Triage & Assessment**: Within **7 calendar days**, we will confirm whether the issue is in scope, assess severity, and share an expected remediation plan.
- **Fix & Coordinated Disclosure**: Once a fix is prepared and verified, we will coordinate a release and publish a GitHub Security Advisory crediting the reporter (unless anonymity is requested).

---

## Security Architecture & In-Scope Areas

The following security boundaries are part of Dockon's core design. Bypassing or weakening any of these controls is **in scope** for vulnerability reports:

### 1. Local CA, HTTPS & OS Trust Store (`crates/router`)

- Dockon's local reverse proxy runs Caddy bound strictly to loopback (`127.0.0.1`) with Caddy's admin API, automatic config saving, and automatic CA trust disabled.
- Local `.test` HTTPS certificates are issued by Caddy's private internal CA.
- On Windows, optional CA trust installs the local CA strictly into the **current-user** `ROOT` certificate store via Windows CryptoAPI (`CertOpenStore`), avoiding machine-wide trust changes without explicit user action.
- Automated CA trust is not currently implemented on macOS or Linux.

### 2. Hosts File Management & Privilege Boundary (`dockon-hosts-helper`)

- The desktop UI and background daemon (`dockond`) run unprivileged.
- Elevated OS hosts-file edits are isolated in `dockon-hosts-helper`, which:
  - Modifies **only** a dedicated UUID-marked block inside the OS hosts file (no arbitrary file paths or shell commands).
  - Rejects symlinks and conflicting host entries.
  - Performs a **pre-flight SHA-256 hash check** of the hosts file before writing to prevent TOCTOU races and creates timestamped backups.
  - Authorizes elevation requests with **single-use tokens that expire after 300 seconds**.
  - Triggers explicit OS elevation prompts (`ShellExecuteExW` `runas` on Windows, `osascript` on macOS, `pkexec` on Linux).

### 3. Downloaded Runtime & Tool Verification (`crates/runtime-manager`)

- Runtime and SDK downloads enforce an **HTTPS-only 25-host allowlist** (`crates/runtime-manager/src/transport.rs`).
- Downloaded archives and binaries are verified against upstream **SHA-256 or SHA-512** checksums before activation.
- Archive extraction (`crates/runtime-manager/src/archive.rs`) blocks path traversal (`..`), Windows reserved device names, symlinks on Windows, and zip bombs (rejecting archives exceeding 4 GiB extracted size or 100,000 files).
- Managed runtime executables undergo **startup SHA-256 re-verification** (`crates/runtime-manager/src/lib.rs`) prior to launch.
- Git template/project imports enforce HTTPS-only URLs (rejecting embedded credentials, query parameters, and fragments) with isolated Git settings (`GIT_CONFIG_NOSYSTEM=1`, `protocol.allow=never`, `--no-recurse-submodules`).
- **Known limitation (explicitly disclosed)**: Upstream publisher **Authenticode and GPG signature verification is not yet implemented** (also disclosed in the desktop UI). Integrity currently relies on HTTPS transport to allowlisted official hosts plus SHA-256/SHA-512 digest verification.

### 4. Local IPC, Data Isolation & Process Boundaries (`crates/ipc`, `crates/provider-native`, `crates/daemon`, `apps/desktop`)

- Daemon IPC listens strictly on local-only transports: Windows Named Pipes configured with `reject_remote_clients(true)` and Unix domain sockets.
- Every IPC request requires a **per-launch UUID bearer token** and is bounded by a **1 MiB** JSON-line frame limit.
- Private daemon data directories are locked down to the current user (`0700` on Unix; current-user SID ACLs via `icacls` on Windows).
- Native project processes are contained using **Windows Job Objects** (`KILL_ON_JOB_CLOSE`) and **Unix process groups** (`dockon-runner`).
- The optional container provider (`crates/provider-container`) enforces digest-pinned images (`@sha256:...`), ownership labels, and isolated networks/volumes.
- The desktop shell enforces a strict Tauri Content Security Policy (`default-src 'self'`).
- Diagnostics exports contain only aggregate, privacy-safe metadata (no file paths, project names, logs, or secrets). External OSV vulnerability lookups (`api.osv.dev`) and AI Guardian (`https://ai.ideavent.tr/v1`) are strictly opt-in; AI API keys are never persisted to disk and are cleared when a request settles.

### 5. Installer & Distribution Security

- **Windows NSIS Installer**:
  - Locks `C:\dockon` with restrictive ACLs (`O:BAG:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;FRFX;;;BU)`), creates a user-writable `C:\dockon\www` workspace directory, and preserves user data on uninstall.
  - Verifies SHA-256 digests of the upstream NSIS template and bundled `VC_redist.x64.exe` during build.
  - **Unsigned Windows binary disclosure**: Current Windows NSIS installers are **not yet Authenticode code-signed**, so Windows SmartScreen may warn on first run. Verify the installer SHA-256 checksum published on the GitHub Release before running.
- **macOS DMG Installer**:
  - Supports Apple Developer ID code signing and notarization via release workflow secrets, verified with `codesign`, `stapler`, and `spctl`.

---

## Out of Scope

- Vulnerabilities solely within upstream runtimes, frameworks, or databases themselves (please report those to the respective upstream project; we will update Dockon's pinned catalogs promptly once upstream patches land).
- Attacks requiring an already compromised local user session or physical access where no Dockon privilege boundary is crossed.
- Denial-of-service or code execution inside developer-authored local project code that the user intentionally chose to run.
