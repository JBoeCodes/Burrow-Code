# Vault and data kept on purpose

Part of the agent manual; [AGENTS.md](../../AGENTS.md) is the entry point.

## Data kept on purpose

- The paused AI company was removed on 2026-11-10 (git tag `company-paused-20261110` keeps the code; record: company assignments). Its 46 tables stay, inert, in databases that have them: never drop them. A queued row it left (`restrictedResume`, an `s-company-` chat turn) is settled once as failed (`run_pump::removed_company_row`). The CFO (`cfo/`) holds the only copies of the company pieces still used; see [CFO](../CFO.md).
- A project's `local-*` workspace id hashes its absolute path, so Move Burrow home changes it. Append-only tables (`audit_log`) keep the id a row was written with; `workspace_aliases.rs` records old to new. Any reader that looks up audit, usage or history rows by workspace id resolves through it (`Aliases::ids_for` for an `IN (...)` filter, `current` to group): see [Move Burrow home](../DIRECTORIES.md#move-burrow-home-2026-11-12).

## The move from the former name (JBOE-240)

On 2026-12-02 the app took the name Burrow; its former name, Hollow, is retired. Every spelling of the former name that an old install left on disk lives in two files and nowhere else: `src-tauri/src/legacy_names.rs` (with `legacy_names_tests.rs`) and `src/legacyNames.ts` (with its test). They move an old install's data once, on the first launch of a Burrow build:

- **App folders** (`migrate_before_boot`, before `config.json` is located): app data, support, caches, logs, WebKit storage and HTTP storage under the old bundle id or folder name, on macOS and Linux, plus `~/.config/<old>` and `~/.cache/<old>`.
- **`config.json`** (`migrate_after_boot`): the old home key becomes `burrowHome`. An install that relied on the old default home folder gets that folder (resolved, so a link records its real target) written as `burrowHome`, so it never switches to the new default `~/Burrow`. Once per machine.
- **Vault dot entries**: every old-name dot entry (`.<old>`, `-history`, `-sync`, `ignore`, `-health.jsonl` and the rest) directly in the vault, each `workspaces/<id>` folder and each workspace's own folder (a linked project or worktree) becomes `.burrow`, `.burrow-history`, `.burrow-sync`, `.burrowignore` and so on. Once per vault (`name-migration.json` in the support folder). The attachments folder is the exception: see below.
- **Keychain**: `secret_store` reads the bundle from the old service when the new one has none, saves it under the new service and removes the old item only after the save.
- **Login item**: an old LaunchAgent is replaced by the new one and removed once the new one is registered.
- **Lid-closed helper**: the old root daemons are removed (and system sleep turned back on if they turned it off) on the helper's next admin prompt, the only time the app runs as root.
- **WebView**: `legacyNames.ts`, imported first by `main.tsx`, moves local storage keys to their `burrow` names, and old chats' fences read as today's names.

Rules: nothing under the new name is overwritten (a folder in both places merges one level deep and a clash stays in the old folder); old data only moves by rename, so it is never deleted unless the move succeeded; every move is logged to stderr and `~/Library/Logs/Burrow/name-migration.log`. A candidate build and a test bed (`BURROW_CONFIG` or `BURROW_APP_DATA_DIR` set) never migrate.

Not migrated, on purpose: agent CLIs' own transcripts and settings (Burrow never wrote MCP entries into them; it passes its servers per run), the Mac mini's `burrow serve` and nightly daemons (installed by hand from `docs/launchd/` and `scripts/release/`), build-target caches (rebuilt), `~/Library/Preferences` (unused), and old-name dot entries in folders that are not a workspace's. Backend parsers (canvas saves, Needs you, next steps) read only today's fence names, so an old chat's unanswered question card is not picked up again.

Kept on purpose under the former name, for good (constants in `legacy_names.rs`): the attachments folder in a chat's folder (`chat::ATTACHMENTS_DIR`; notes and saved chats link into it by absolute path, and the Swift app uses the same folder); the iPhone app's bundle id, APNs topics and App Attest App ID (`push::TOPIC`, `approvals_api::APP_ID`: tied to its App Store Connect record). Also kept, outside Rust: the self-signed certificate name in `tauri.conf.json` and `scripts/release/build-app.mjs` (the only one in the login keychain), and the R2 bucket default in `scripts/release/r2-uploader.mjs`. The approval signature prefixes (`burrow-approval-key-v1`, `burrow-approval-v1`) and `burrow-pair-v1` use the new name on both sides; the companion re-signed its decision vector.

## Vault and directories

- Workspace catch-up, task review labels, Calendar refresh and recovery: [Catching up a stale workspace](../reference/vault.md#catching-up-a-stale-workspace).
- Projects + Vault setup, external project discovery, live Library reads and the refresh/ignore contract: [Projects and Vault directories](../DIRECTORIES.md). Setup lives in Settings → Burrow folder.
