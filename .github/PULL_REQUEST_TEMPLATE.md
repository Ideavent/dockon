## Summary

<!-- Briefly describe what this pull request changes and why. -->

## Related Issue

<!-- Link any related issues, e.g., Closes #123 or Refs #456 -->
Closes #

## Type of Change

- [ ] Bug fix (non-breaking change that fixes an issue)
- [ ] New feature (non-breaking change that adds functionality)
- [ ] Breaking change (fix or feature that changes existing behavior or contracts)
- [ ] Refactor / chore (no functional change)
- [ ] Documentation update
- [ ] Tests / CI / Packaging
- [ ] Security hardening

## Testing & Verification

Run the applicable workspace checks locally and mark what you verified:

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `pnpm typecheck`
- [ ] `pnpm format:check`
- [ ] `pnpm build`
- [ ] Relevant smoke tests (`node scripts/smoke.mjs`, `node scripts/project-smoke.mjs`, `node scripts/router-smoke.mjs`, `node scripts/runtime-smoke.mjs`)

<!-- Optional: note your OS/architecture and any smoke test flags used. -->

## Cross-Platform & Security Checklist

- [ ] No global `PATH` mutation; managed runtimes and tools stay scoped per project.
- [ ] Services and daemon IPC remain strictly loopback-only with authentication and frame limits preserved.
- [ ] Elevated operations remain scoped to `dockon-hosts-helper` (no unnecessary privilege escalation in daemon/UI).
- [ ] Any new downloads enforce HTTPS from allowlisted hosts with SHA-256/SHA-512 verification and safe archive extraction.
- [ ] Cross-platform impact considered (Windows / macOS / Linux) and relevant docs or `schemas/project-manifest.schema.json` updated.
- [ ] No secrets, credentials, or local machine paths are included in the diff.
