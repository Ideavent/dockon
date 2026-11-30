# Packaging Manifests (Winget & Homebrew Cask)

This directory contains release packaging manifest drafts for **Dockon `v0.1.13`** (the first public open-source release).

The manifests intentionally include `<REPLACE_WITH_*_SHA256>` placeholders so they can be finalized immediately after `.github/workflows/release.yml` publishes the `v0.1.13` GitHub Release and its `SHA256SUMS.txt` file.

## Release Artifacts

The [Release workflow](../.github/workflows/release.yml) publishes the following assets to `https://github.com/Ideavent/dockon/releases/tag/v0.1.13`:

| Platform | Artifact Filename | Checksum File |
| --- | --- | --- |
| Windows x64 (NSIS) | `dockon_0.1.13_x64-setup.exe` | `dockon_0.1.13_x64-setup.exe.sha256` |
| macOS Apple Silicon (`arm64`) | `dockon_0.1.13_aarch64.dmg` | `dockon_0.1.13_aarch64.dmg.sha256` |
| macOS Intel (`x64`) | `dockon_0.1.13_x64.dmg` | `dockon_0.1.13_x64.dmg.sha256` |
| Combined checksums | `SHA256SUMS.txt` | — |

> **Note on filenames:** Both the Windows NSIS setup executable (`dockon_0.1.13_x64-setup.exe`) and the macOS `.app` bundle / `.dmg` archives (`dockon.app`, `dockon_0.1.13_aarch64.dmg`, `dockon_0.1.13_x64.dmg`) use lowercase `dockon` to match `"productName": "dockon"` in [`apps/desktop/src-tauri/tauri.conf.json`](../apps/desktop/src-tauri/tauri.conf.json).

---

## 1. Download `SHA256SUMS.txt`

After publishing the `v0.1.13` GitHub Release (non-draft), fetch the published checksums:

```bash
curl -fsSLO https://github.com/Ideavent/dockon/releases/download/v0.1.13/SHA256SUMS.txt
cat SHA256SUMS.txt
```

---

## 2. Submit to Winget (`microsoft/winget-pkgs`)

Files in [`packaging/winget/`](winget/):

- `Ideavent.Dockon.yaml` — Version manifest (`ManifestVersion: 1.6.0`)
- `Ideavent.Dockon.installer.yaml` — Installer manifest (`InstallerType: nullsoft`, `Scope: machine`, silent switch `/S`, `UpgradeBehavior: install`)
- `Ideavent.Dockon.locale.en-US.yaml` — Default `en-US` locale manifest

### Steps

1. Copy the 64-character SHA-256 hash for `dockon_0.1.13_x64-setup.exe` from `SHA256SUMS.txt` and replace `<REPLACE_WITH_WINDOWS_EXE_SHA256>` in `packaging/winget/Ideavent.Dockon.installer.yaml` (uppercase hex is canonical in `winget-pkgs`).
2. Optionally uncomment and set `ReleaseDate` in `Ideavent.Dockon.installer.yaml` to the `YYYY-MM-DD` publication date of `v0.1.13`.
3. Validate the manifests on Windows:

   ```powershell
   winget validate --manifest packaging/winget
   ```

4. Test a local install on a disposable Windows machine (requires administrator elevation):

   ```powershell
   winget settings --enable LocalManifestFiles
   winget install --manifest packaging/winget
   ```

5. Fork [`microsoft/winget-pkgs`](https://github.com/microsoft/winget-pkgs), copy all three YAML files into:

   ```text
   manifests/i/Ideavent/Dockon/0.1.13/
   ```

   and open a pull request. Alternatively, automate updates for subsequent releases with [`wingetcreate`](https://github.com/microsoft/winget-create):

   ```powershell
   wingetcreate submit packaging/winget
   ```

---

## 3. Publish to Homebrew (Tap & `Homebrew/homebrew-cask`)

File: [`packaging/homebrew/dockon.rb`](homebrew/dockon.rb)

### Steps

1. Copy the lowercase 64-character SHA-256 hashes from `SHA256SUMS.txt` into `packaging/homebrew/dockon.rb`:
   - `<REPLACE_WITH_ARM64_DMG_SHA256>` → hash of `dockon_0.1.13_aarch64.dmg`
   - `<REPLACE_WITH_X64_DMG_SHA256>` → hash of `dockon_0.1.13_x64.dmg`
2. Verify the cask on macOS:

   ```bash
   brew audit --cask --strict ./packaging/homebrew/dockon.rb
   brew style ./packaging/homebrew/dockon.rb
   brew install --cask ./packaging/homebrew/dockon.rb
   ```

   > **Note on unsigned macOS releases:** Until Apple Developer ID signing and notarization secrets (`APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`) are configured in GitHub Actions, macOS releases are ad-hoc signed. End users installing an ad-hoc signed cask need `brew install --cask --no-quarantine ...`, and upstream `Homebrew/homebrew-cask` requires notarized binaries.

3. **Option A — Ideavent Homebrew Tap (immediate availability):**
   - Create repository `Ideavent/homebrew-tap` with `Casks/dockon.rb` copied from `packaging/homebrew/dockon.rb`.
   - Users can immediately install Dockon via:

     ```bash
     brew install --cask ideavent/tap/dockon
     ```

4. **Option B — Official `Homebrew/homebrew-cask`:**
   - Once `Ideavent/dockon` meets Homebrew's notability thresholds and macOS releases are Developer ID signed & notarized, fork [`Homebrew/homebrew-cask`](https://github.com/Homebrew/homebrew-cask), place `dockon.rb` at `Casks/d/dockon.rb`, verify `brew audit --new --cask dockon`, and open a pull request.

### `zap trash` Data Warning

Running `brew uninstall --cask dockon` removes `/Applications/dockon.app` while preserving user data. Running `brew uninstall --cask --zap dockon` additionally removes `~/Library/Application Support/dev.dockon.dockon` (which holds Dockon's local database, runtimes, router CA, preferences, and the default macOS `www` workspace unless `DOCKON_WWW_DIR` is overridden) along with the `dev.dockon.desktop` LaunchAgent, caches, preferences, and saved state.
