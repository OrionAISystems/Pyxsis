# Release publication

Pyxsis uses one public repository for source, installers, and updater metadata. No cross-repository GitHub App is required.

1. Update the version in `package.json`, the three crate manifests, and `src-tauri/tauri.conf.json`; refresh lockfiles. Update the changelog.
2. Run frontend build, `cargo fmt --all --check`, workspace tests, Clippy, and `npm run verify:release`. After building the installer, run `npm run test:installer-hooks` to check remembered QA defaults, custom folders, explicit `/D` overrides, and hook compilation without replacing an installed app. Run the opt-in synthetic-window hardware test on an interactive Windows session for capture changes. Inspect the native rendered app, installer capture-folder page, shortcut collision behavior, and signed update path when affected.
3. Ensure `TAURI_SIGNING_PRIVATE_KEY` exists as a repository Actions secret. Its public key must match the updater configuration. Never check a private key into source or attach it to a release. Keep an independent protected backup; key loss prevents the installed updater from trusting a new key.
4. Commit and push when authorized, then tag the verified commit as `vX.Y.Z`. The release workflow builds and installs the x86-64 Arch package in an isolated Arch container. The Windows job builds the signed installer and standalone CLI and validates the Linux checksum before publishing the complete draft.
5. Confirm the release includes the NSIS installer, its `.sig`, the standalone Windows CLI, `SHA256SUMS.txt`, `latest.json`, and the Arch package with its `.sha256` file. The workflow downloads and verifies the public Arch package. Run `node scripts/verify-release.mjs --public` to verify the Windows updater feed and installer against the embedded public key.

Arch users install the `pyxsis-<version>-1-x86_64.pkg.tar.zst` asset with
`pacman -U` after checking its accompanying `.sha256` file. The package
includes both Pyxsis and `pyxsis-cli`. Run **Build Pyxsis Arch Linux package**
manually in Actions for a package from a branch without publishing a release.

Local release preparation:

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = 'C:\protected\pyxsis-updater.key'
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ''
npm run desktop:build
node scripts/prepare-release.mjs
Remove-Item Env:\TAURI_SIGNING_PRIVATE_KEY
Remove-Item Env:\TAURI_SIGNING_PRIVATE_KEY_PASSWORD
```

Signatures protect updater authenticity; they are **not Windows Authenticode certificates**. The initial installer is not Authenticode signed and may display Windows publisher/SmartScreen prompts. Verify published checksums before installing.

Never include screenshots, recordings, local state, QA output, or signing keys in public artifacts. The release directory is assembled from an explicit installer/CLI/manifest allowlist. Passive updater installs skip the capture-folder chooser, and the app prevents updater installation while a recording owns its lock.
