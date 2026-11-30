# Dockon Screenshots & Demo Assets

This directory holds screenshots and demo recordings embedded in the root [`README.md`](../../README.md) (and [`README.tr.md`](../../README.tr.md)).

## Recommended Assets

Capture assets using clean sample projects (no personal file paths, real credentials, or private domains):

| Filename | Recommended Resolution | Format | What to Show |
| --- | --- | --- | --- |
| `dashboard.png` | `1440×900` (1x or 2x Retina) | PNG | Main **Projects** screen with 2–3 realistic projects (e.g., Laravel/PHP, React/Vite, Python/Django), showing running/stopped states, `.test` links, and quick actions. |
| `project-wizard.png` | `1440×900` | PNG | **New Project** wizard showing language/framework template selection (e.g., Laravel, React, Django, Spring Boot, or Flutter), runtime picker, and optional database/mail toggles. |
| `runtimes.png` | `1440×900` | PNG | **Settings → Versions and services** page showing side-by-side installed runtimes (PHP, Node.js, Apache, Nginx, Caddy, Composer, Python, etc.) with version badges and update status. |
| `router-https.png` | `1440×900` | PNG | **Local domains** / **Project settings → Mail and address** view highlighting `.test` domain configuration, HTTPS toggle, and Mailpit inbox links (`mail.<domain>`, `webmail.<domain>`). |
| `demo.gif` | `1280×800` (15–30s, `< 8 MB`) | GIF | End-to-end flow: create or select a project → start it natively → open its local `.test` URL in the browser → view live logs/tasks. |

## Capture Guidelines

- **Resolution & aspect ratio:** Use `1440×900` (`16:10`) for static PNG screenshots so table layouts and cards remain crisp without horizontal clipping.
- **Language:** Capture the primary set in **English** (the default language for `README.md`).
- **Sanitization:** Avoid capturing personal usernames in paths (prefer `C:\dockon\www\demo-app` or `~/dockon/www/demo-app`), real tokens, or non-loopback addresses.
- **Optimization:** Compress PNG files (e.g., with `oxipng` or `pngquant`) and keep `demo.gif` under `8 MB` (12–15 fps is ideal) so the repository stays fast to clone.

## Current Status & Refreshing Assets

All 5 assets (`dashboard.png`, `project-wizard.png`, `runtimes.png`, `router-https.png`, and `demo.gif`) are committed in this directory and embedded directly in [`README.md`](../../README.md) and [`README.tr.md`](../../README.tr.md).

When updating UI flows or shipping major visual changes:

1. Re-capture and replace the matching file(s) in `docs/screenshots/` keeping the exact filenames above.
2. Verify all images remain crisp at `1440×900` (`1280×800` and `< 8 MB` for `demo.gif`) with sanitized demo paths and English UI copy.
3. Preview both [`README.md`](../../README.md) and [`README.tr.md`](../../README.tr.md) to confirm zero broken embeds or awkward cropping.
