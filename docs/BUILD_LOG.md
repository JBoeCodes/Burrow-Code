# Build Log

Chronological log of substantive changes, newest first.

## 2026-12-03: The app is Burrow; one-time move from the former name (JBOE-240)

- **What:** On top of the scripted rename (`0ac420a`), the branch builds and passes again and carries the move of an old install's data. New `src-tauri/src/legacy_names.rs` (with `legacy_names_tests.rs`) and `src/legacyNames.ts` (with its test) move an old install's app folders, `config.json` home key, vault dot entries, Keychain bundle, login item, lid-closed helper and local storage once, and read old chats' fences as today's names. Names held outside this repo keep the former spelling: the chat attachments folder (`.hollow-attachments`), the iPhone app's bundle id, APNs topics and App Attest App ID (`com.hollow.app.companion`, placeholder team), the local signing identity ("Hollow Dev Signing"), the R2 bucket default (`hollow-updates`), and the Spotlight domain and item ids. The attestation vector keeps the values it was signed over; the decision vector was re-signed over the new `burrow-approval-v1` message. Fixes: canvas kit bundles and CSP hashes regenerated (`npm run kit:build`), the `BU` monogram pin, two move-home stem pins, a move-home id-rewrite test whose input no longer matched its id map, `cargo fmt`, and the vendored ctx-scan hash record.
- **Why:** The former name is retired and the app family is Burrow. A machine that ran the old app must keep its data, and an install on the old default home keeps that folder as its explicit home.
- **Verified:** `npm run plan:check`, `npm run typecheck` pass; `npx vitest run --maxWorkers=4` 4,855 passed in 521 files; `npm run test:scripts` 705 pass, 0 fail; `npm run build` and `npm run bundle:budget` pass; `cargo fmt --check` and `cargo clippy --lib --tests -- -D warnings` clean; `cargo test --lib` 8,022 passed, 64 ignored (run with `core.fsmonitor=false` set through `GIT_CONFIG_*` because a global fsmonitor stalls git in test temp folders; the 8 git-hardening tests that refuse that environment by design pass when run without it); `node scripts/check-module-map.mjs` ok.

## 2026-11-21: Initial public release (Burrow Code)

- **What:** Prepared clean public repository for Burrow Code. Generalized hardcoded integrations (Microsoft 365 OAuth, Linear tracker team/org pins, Notion importer defaults, updates host, bundle identifier, and signing team), removed internal benchmark and historical archive folders, and verified all unit, script, build, and Rust gates.
- **Why:** Publish Burrow Code as a clean, self-contained open-source desktop workspace with no private context, vault data, or organization-specific identifiers.
- **Verified:** `npm run gate` (frontend typecheck, vitest, script tests, production build, bundle budget, `cargo fmt --check`, `cargo clippy --lib --tests -- -D warnings`, `cargo test --lib`) and zero-leak audit scan.
