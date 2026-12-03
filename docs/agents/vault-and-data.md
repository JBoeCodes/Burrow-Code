# Vault and data kept on purpose

Part of the agent manual; [AGENTS.md](../../AGENTS.md) is the entry point.

## Data kept on purpose

- The paused AI company was removed on 2026-11-10 (git tag `company-paused-20261110` keeps the code; record: company assignments). Its 46 tables stay, inert, in databases that have them: never drop them. A queued row it left (`restrictedResume`, an `s-company-` chat turn) is settled once as failed (`run_pump::removed_company_row`). The CFO (`cfo/`) holds the only copies of the company pieces still used; see [CFO](../CFO.md).
- A project's `local-*` workspace id hashes its absolute path, so Move Burrow home changes it. Append-only tables (`audit_log`) keep the id a row was written with; `workspace_aliases.rs` records old to new. Any reader that looks up audit, usage or history rows by workspace id resolves through it (`Aliases::ids_for` for an `IN (...)` filter, `current` to group): see [Move Burrow home](../DIRECTORIES.md#move-burrow-home-2026-11-12).

## The move from the former name (JBOE-240)

On 2026-12-02 the app took the name Burrow; its former name, Hollow, is retired. Every spelling of the former name that an old install left on disk lives in two files and nowhere else: `src-tauri/src/legacy_names.rs` (with `legacy_names_tests.rs`) and `src/legacyNames.ts` (with its test). One exception: `src/components/sandbox-doc.js`, inlined into canvas frames by hash, cannot import them, so it spells the old name once to give old canvases their runtime global and events. Only an installed everyday build moves anything: never a review build, a test bed (`BURROW_CONFIG` or `BURROW_APP_DATA_DIR` set), an unbundled dev binary, a bundle built inside a cargo `target` folder, or `burrow serve`. The Keychain move has the same gate and also waits until the old app is not running.

**Before installing.**

- Quit the old app first. Builds older than 2026-11-11 hold no single-instance lock, so a running one is not detected.
- Do not run a dev build against real data. It does not migrate, so it sees no config and offers setup.
- On a headless machine, stop the old `serve` daemon first: it holds the old app's lock, and Burrow refuses to launch while that lock is held.
- `vaultPath`, `projectsPath` and `gitReposPath` in `config.json` are left as written, so they must name a path that still exists after the home folder is renamed. Rename the home folder with Move Burrow home (Settings, Burrow folder), which updates them and rekeys the Sessions database.

Moved once, on the first launch:

- **App folders** (`migrate_before_boot`, before `config.json` is located): app data, support, caches, logs, WebKit storage and HTTP storage under the old bundle id or folder name, on macOS and Linux, plus `~/.config/<old>` (either case) and `~/.cache/<old>`. While the old app holds its single-instance lock nothing moves and the launch stops with an alert asking to quit it. If an old `config.json` is left behind with no new one, the launch stops with an alert instead of starting setup beside it. A lock file the launch already recreated under the new name is dropped from the old folder.
- **`config.json`'s home**: the old home key becomes `burrowHome`. An install that relied on the old default home gets that folder written as `burrowHome`. The rule: resolve links; when the real folder still has the old name directly in the home folder and a link there names the same folder (for example `~/Workspace` beside `~/Hollow`), record the link, since the old name is the one that goes away; otherwise record the real folder. Marked done only once a value is written or `burrowHome` already exists; a recorded home that later disappears logs a warning on each launch. `vaultPath`, `projectsPath` and `gitReposPath` are left as written: the Sessions database is keyed by the vault's real path, so rewriting them would orphan it. A vault path that no longer exists leaves the watcher and schedulers off until it is fixed.
- **Vault dot entries**: old-name dot entries directly in the vault and each `workspaces/<id>` folder become `.burrow`, `.burrow-history`, `.burrow-sync`, `.burrowignore` and so on. In a workspace's own folder outside the vault (a linked project or worktree) what git tracks there is the repository's own file and keeps its name: a tracked file stays, a folder holding tracked files has only its untracked files moved one by one into the new folder, and when git is missing or refuses inside a repository the entry is left alone and tried again next launch (outside any repository, a refusal means nothing is tracked). A vault is marked done only when every move finished; a clash or failure is tried again next launch. The attachments folder is the exception: see below.
- **Keychain**: `secret_store` reads the bundle from the old service when the new one has none, saves it under the new service and removes the old item only after the save. Logged to the migration log.
- **Login item**: an old LaunchAgent is replaced by the new one and removed once the new one is registered.
- **Lid-closed helper**: the old root daemons are removed (and system sleep turned back on if they turned it off) on the helper's next admin prompt, the only time the app runs as root.
- **WebView**: `legacyNames.ts`, imported first by `main.tsx`, moves local storage keys to their `burrow` names.

Read either way, for good (nothing rewritten; the next save writes the new form): the format keys of canvas and review sidecars, settings exports, history run manifests and run receipts; built-in connector ids and origins in `connectors.json`; tool names in a workflow's `allowed_tools` and `disallowed_tools`, and in its approval stamp (an old deny still blocks, and a workflow whose only change is the rename stays approved); a project's old ignore file and old setup hook path; the old approval and pairing signature prefixes from an iPhone or companion not yet updated (Burrow signs and sends only the new ones); old chats' fences and agent-facing blocks (only the app's own fence and block names, and only where the app puts them: a fence opener outside any other fence, and the blocks a turn opens with; code samples, prose and any other tag are shown as written); old canvases' `window.<old>Canvas` runtime global and `<old>-init`, `<old>-theme` and `<old>-texture` events.

Every move is logged to stderr and `~/Library/Logs/Burrow/name-migration.log`. Nothing under the new name is overwritten (a folder in both places merges one level deep and a clash stays in the old folder); old data only moves by rename, so it is never deleted unless the move succeeded.

Not migrated, on purpose: agent CLIs' own transcripts and settings (Burrow passes its servers per run), the Mac mini's `burrow serve` and nightly daemons (installed by hand from `docs/launchd/` and `scripts/release/`; serve never migrates, so a headless machine needs its folders moved by hand), git refs Burrow wrote in repositories under the old name (checkpoints, session and folder refs stay where they are and the app no longer lists them), build-target caches (rebuilt), `~/Library/Preferences` (unused), and old dot entries in folders that are not a workspace's. Backend parsers (canvas saves, Needs you, next steps) read only today's fence names, so an old chat's unanswered question card is not picked up again.

Kept under the former name, for good (constants in `legacy_names.rs`): the attachments folder in a chat's folder (`chat::ATTACHMENTS_DIR`; notes and saved chats link into it by absolute path, and the Swift app uses the same folder); the iPhone app's bundle id, APNs topics and App Attest App ID (`push::TOPIC`, `approvals_api::APP_ID`: tied to its App Store Connect record). Also kept, outside Rust: the self-signed certificate name in `tauri.conf.json` and `scripts/release/build-app.mjs` (the only one in the login keychain), and the R2 bucket default in `scripts/release/r2-uploader.mjs`.

## Vault and directories

- Workspace catch-up, task review labels, Calendar refresh and recovery: [Catching up a stale workspace](../reference/vault.md#catching-up-a-stale-workspace).
- Projects + Vault setup, external project discovery, live Library reads and the refresh/ignore contract: [Projects and Vault directories](../DIRECTORIES.md). Setup lives in Settings → Burrow folder.
