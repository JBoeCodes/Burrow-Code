//! The app's former name, in one place (the 2026-12-02 rename).
//!
//! Until 2026-12-02 this app was called Hollow: bundle id `com.hollow.app`,
//! support folders `Hollow`/`hollow`, Keychain service `com.hollow.secrets`,
//! dot folders `.hollow*` in the vault and its workspaces, the login item
//! `Hollow.plist` and the lid-closed helper's `com.hollow.app.lid-closed`
//! daemons. The former name is retired, so the app is Burrow. This
//! module holds every old-name literal the one-time move needs, and nothing
//! else in the tree spells the old name (`src/legacyNames.ts` is the
//! WebView's half: its local storage keys and old chats' fence names).
//!
//! **Rules.** Every step is idempotent and runs again harmlessly. Nothing
//! that already exists under the new name is overwritten: a folder present
//! under both names is merged one level deep, and an entry present in both
//! stays in the old folder (logged). Old data goes only through a rename
//! (atomic), so it is never deleted unless its move succeeded. Every move is
//! logged to stderr and to `~/Library/Logs/Burrow/name-migration.log`.
//!
//! **What runs when.**
//! - [`migrate_before_boot`]: the app's folders, before `config.json` is
//!   located (it lives in the old support folder on an old install).
//! - [`migrate_after_boot`]: `config.json`'s home key and the vault's dot
//!   entries, once per vault (a marker in the support folder).
//! - [`migrate_login_item`]: the run-at-login LaunchAgent, with the app.
//! - `secret_store` reads [`OLD_SECRET_SERVICE`] when the new bundle item is
//!   missing; [`old_lid_helper_removal`] rides on the lid helper's next admin
//!   prompt.
//!
//! A candidate (review) build and a process with `BURROW_CONFIG` or
//! `BURROW_APP_DATA_DIR` set (test beds) never migrate.

use std::path::{Path, PathBuf};

/// The old bundle identifier: app data, WebKit storage and launchd labels.
pub(crate) const OLD_IDENTIFIER: &str = "com.hollow.app";
/// The old folder name under Application Support, Logs and `~/.config`,
/// and the old default home folder (`~/Hollow`).
const OLD_SUPPORT_NAME: &str = "Hollow";
/// The old folder name under the caches.
const OLD_CACHE_NAME: &str = "hollow";
/// The old Keychain service of the secret bundle.
pub(crate) const OLD_SECRET_SERVICE: &str = "com.hollow.secrets";
/// The pre-bundle Keychain services (`secret_store::legacy_location`).
pub(crate) const OLD_CLAUDE_ACCOUNTS_SERVICE: &str = "com.hollow.claude-accounts";
pub(crate) const OLD_JEV_SERVICE: &str = "com.hollow.jev";
/// `config.json`'s old home key.
const OLD_HOME_KEY: &str = "hollowHome";
const NEW_HOME_KEY: &str = "burrowHome";
/// Every dot entry the app made in a vault or workspace folder started with
/// this (`.hollow`, `.hollow-history`, `.hollow-sync`,
/// `.hollowignore`, `.hollow-health.jsonl`, ...).
const OLD_DOT_PREFIX: &str = ".hollow";
const NEW_DOT_PREFIX: &str = ".burrow";
/// The autostart plugin's LaunchAgent is named after the product.
const OLD_LOGIN_ITEM: &str = "Hollow.plist";
/// The lid-closed helper's old launchd labels, plists and root folder.
const OLD_LID_LABELS: [&str; 2] = [
    "com.hollow.app.lid-closed",
    "com.hollow.app.lid-closed-restore",
];
const OLD_LID_PLISTS: [&str; 2] = [
    "/Library/LaunchDaemons/com.hollow.app.lid-closed.plist",
    "/Library/LaunchDaemons/com.hollow.app.lid-closed-restore.plist",
];
const OLD_LID_ROOT: &str = "/var/db/hollow";
/// The attachments folder in a chat's folder keeps the former name for good
/// (not a migration): notes and saved chats link into it by absolute path,
/// and the Swift app uses the same folder. The dot-entry move skips it.
pub(crate) const ATTACHMENTS_DIR: &str = ".hollow-attachments";
/// The iPhone app's bundle id: tied to its App Store Connect record, so it
/// keeps the old name for good (not a migration). The APNs topics and the
/// App Attest App ID derive from it (`phone_access::push`, `approvals_api`).
pub(crate) const COMPANION_BUNDLE_ID: &str = "com.hollow.app.companion";
pub(crate) const COMPANION_LIVE_ACTIVITY_TOPIC: &str =
    "com.hollow.app.companion.push-type.liveactivity";
pub(crate) const COMPANION_APP_ID: &str = "TEAM000000.com.hollow.app.companion";
/// Written in the support folder once a vault's steps ran.
const MARKER: &str = "name-migration.json";

/// What one step did, for the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Moved {
    /// The whole folder or file was renamed.
    Renamed { from: PathBuf, to: PathBuf },
    /// Both existed: these children moved, these stayed in the old folder.
    Merged {
        from: PathBuf,
        to: PathBuf,
        moved: Vec<String>,
        kept: Vec<String>,
    },
    /// The rename failed; the old data is untouched.
    Failed { from: PathBuf, error: String },
}

impl std::fmt::Display for Moved {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Moved::Renamed { from, to } => {
                write!(f, "moved {} to {}", from.display(), to.display())
            }
            Moved::Merged {
                from,
                to,
                moved,
                kept,
            } => write!(
                f,
                "merged {} into {}: moved {:?}, kept in the old folder (already in the new one) {:?}",
                from.display(),
                to.display(),
                moved,
                kept
            ),
            Moved::Failed { from, error } => {
                write!(f, "could not move {}: {error}; left as it was", from.display())
            }
        }
    }
}

fn exists(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// Move `from` to `to` without overwriting anything. A missing `from` is a
/// no-op (`None`). Two folders merge one level deep; a file or link that
/// meets anything at `to` stays put.
pub(crate) fn move_entry(from: &Path, to: &Path) -> Option<Moved> {
    let meta = std::fs::symlink_metadata(from).ok()?;
    if !exists(to) {
        if let Some(parent) = to.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                return Some(Moved::Failed {
                    from: from.into(),
                    error: e.to_string(),
                });
            }
        }
        return Some(match std::fs::rename(from, to) {
            Ok(()) => Moved::Renamed {
                from: from.into(),
                to: to.into(),
            },
            Err(e) => Moved::Failed {
                from: from.into(),
                error: e.to_string(),
            },
        });
    }
    let to_is_dir = std::fs::symlink_metadata(to).is_ok_and(|m| m.is_dir());
    if !meta.is_dir() || !to_is_dir {
        return Some(Moved::Merged {
            from: from.into(),
            to: to.into(),
            moved: vec![],
            kept: vec![from
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()],
        });
    }
    let (mut moved, mut kept) = (Vec::new(), Vec::new());
    let entries = match std::fs::read_dir(from) {
        Ok(entries) => entries,
        Err(e) => {
            return Some(Moved::Failed {
                from: from.into(),
                error: e.to_string(),
            })
        }
    };
    let mut names: Vec<_> = entries.flatten().map(|e| e.file_name()).collect();
    names.sort();
    for name in names {
        let label = name.to_string_lossy().into_owned();
        let target = to.join(&name);
        if exists(&target) || std::fs::rename(from.join(&name), &target).is_err() {
            kept.push(label);
        } else {
            moved.push(label);
        }
    }
    // Only an emptied folder goes.
    let _ = std::fs::remove_dir(from);
    Some(Moved::Merged {
        from: from.into(),
        to: to.into(),
        moved,
        kept,
    })
}

/// The app folders an old install has, each with its new place. `data` is
/// `dirs::data_local_dir` (app data, support), `cache` `dirs::cache_dir`.
pub(crate) fn folder_moves(home: &Path, data: &Path, cache: &Path) -> Vec<(PathBuf, PathBuf)> {
    let everyday = crate::instance::Instance::everyday();
    let (id, support, caches) = (
        everyday.app_data_name(),
        everyday.support_name(),
        everyday.cache_name(),
    );
    let library = home.join("Library");
    let mut moves = vec![
        (data.join(OLD_IDENTIFIER), data.join(&id)),
        (data.join(OLD_SUPPORT_NAME), data.join(&support)),
        (cache.join(OLD_IDENTIFIER), cache.join(&id)),
        (cache.join(OLD_CACHE_NAME), cache.join(&caches)),
        (
            home.join(".config").join(OLD_IDENTIFIER),
            home.join(".config").join(&id),
        ),
        (
            home.join(".config").join(OLD_SUPPORT_NAME),
            home.join(".config").join(&support),
        ),
        (
            home.join(".cache").join(OLD_CACHE_NAME),
            home.join(".cache").join(&caches),
        ),
        (
            library.join("Logs").join(OLD_SUPPORT_NAME),
            library.join("Logs").join(&support),
        ),
        (
            library.join("WebKit").join(OLD_IDENTIFIER),
            library.join("WebKit").join(&id),
        ),
        (
            library.join("HTTPStorages").join(OLD_IDENTIFIER),
            library.join("HTTPStorages").join(&id),
        ),
    ];
    let mut seen = std::collections::HashSet::new();
    moves.retain(|(from, _)| seen.insert(from.clone()));
    moves
}

/// Whether this process may move anything: the everyday app, not a test bed.
fn may_migrate() -> bool {
    !crate::instance::current().is_candidate()
        && std::env::var_os("BURROW_CONFIG").is_none()
        && std::env::var_os("BURROW_APP_DATA_DIR").is_none()
}

fn log(home: &Path, lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    use std::io::Write;
    let dir = crate::instance::logs_dir(home);
    let _ = std::fs::create_dir_all(&dir);
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("name-migration.log"));
    let stamp = chrono::Local::now().format("%Y-%m-%d %-I:%M:%S %p");
    for line in lines {
        eprintln!("[name-migration] {line}");
        if let Ok(mut f) = file.as_ref() {
            let _ = writeln!(f, "{stamp} {line}");
        }
    }
}

/// The app folders, before `config.json` is located.
pub(crate) fn migrate_before_boot() {
    if !may_migrate() {
        return;
    }
    let (Some(home), Some(data)) = (
        dirs::home_dir(),
        dirs::data_local_dir().or_else(dirs::data_dir),
    ) else {
        return;
    };
    let cache = dirs::cache_dir().unwrap_or_else(|| home.join(".cache"));
    let lines = run_folder_moves(&folder_moves(&home, &data, &cache));
    log(&home, &lines);
}

pub(crate) fn run_folder_moves(moves: &[(PathBuf, PathBuf)]) -> Vec<String> {
    moves
        .iter()
        .filter_map(|(from, to)| move_entry(from, to))
        .map(|m| m.to_string())
        .collect()
}

/// `config.json`'s home: an old `hollowHome` becomes `burrowHome`; an
/// install that relied on the default home (`~/Hollow`) gets the folder that
/// actually exists recorded as its explicit home, so it never switches to
/// the new default (`~/Burrow`). Returns the new map when anything changed.
pub(crate) fn migrate_config_home(
    map: &serde_json::Map<String, serde_json::Value>,
    home: &Path,
) -> Option<serde_json::Map<String, serde_json::Value>> {
    let mut map = map.clone();
    if let Some(old) = map.remove(OLD_HOME_KEY) {
        map.entry(NEW_HOME_KEY).or_insert(old);
        return Some(map);
    }
    if map.contains_key(NEW_HOME_KEY) {
        return None;
    }
    let old_default = home.join(OLD_SUPPORT_NAME);
    let real = std::fs::canonicalize(&old_default).ok()?;
    if !real.is_dir() {
        return None;
    }
    map.insert(
        NEW_HOME_KEY.into(),
        serde_json::json!(real.to_string_lossy()),
    );
    Some(map)
}

/// Rename every `.hollow*` entry directly in `dir` to `.burrow*`.
pub(crate) fn migrate_dot_entries(dir: &Path) -> Vec<Moved> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return vec![];
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(OLD_DOT_PREFIX) && n != ATTACHMENTS_DIR)
        .collect();
    names.sort();
    names
        .iter()
        .filter_map(|name| {
            let new = format!("{NEW_DOT_PREFIX}{}", &name[OLD_DOT_PREFIX.len()..]);
            move_entry(&dir.join(name), &dir.join(new))
        })
        .collect()
}

/// The folders a vault's dot entries may be in: the vault, each workspace
/// folder and each workspace's own folder (a linked project or worktree).
fn vault_folders(vault: &Path) -> Vec<PathBuf> {
    let mut out = vec![vault.to_path_buf()];
    if let Ok(entries) = std::fs::read_dir(vault.join("workspaces")) {
        out.extend(
            entries
                .flatten()
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| e.path()),
        );
    }
    if let Ok(list) = crate::workspaces::list(vault) {
        out.extend(list.into_iter().map(|w| PathBuf::from(w.cwd)));
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|p| !p.as_os_str().is_empty() && seen.insert(p.clone()));
    out
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Marker {
    /// The home step ran on a readable `config.json`.
    #[serde(default)]
    config_home: bool,
    #[serde(default)]
    vaults: Vec<String>,
}

/// `config.json`'s home key and the vault's dot entries, once per vault.
pub(crate) fn migrate_after_boot(config_path: &Path, vault: Option<&Path>) {
    if !may_migrate() {
        return;
    }
    let (Some(home), Some(support)) = (dirs::home_dir(), crate::instance::support_dir()) else {
        return;
    };
    let lines = after_boot_in(&home, &support, config_path, vault);
    log(&home, &lines);
}

pub(crate) fn after_boot_in(
    home: &Path,
    support: &Path,
    config_path: &Path,
    vault: Option<&Path>,
) -> Vec<String> {
    let mut lines = Vec::new();
    let marker_path = support.join(MARKER);
    let mut marker: Marker = std::fs::read_to_string(&marker_path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let config: Option<serde_json::Map<String, serde_json::Value>> =
        std::fs::read_to_string(config_path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok());
    // Once per machine, so a home changed later is never put back.
    if let Some(map) = config.as_ref().filter(|_| !marker.config_home) {
        marker.config_home = true;
        if let Some(new) = migrate_config_home(map, home) {
            let sorted: std::collections::BTreeMap<_, _> = new.into_iter().collect();
            match crate::setup::publish_config(config_path, &sorted) {
                Ok(()) => lines.push(format!(
                    "config.json: home recorded as {}",
                    sorted
                        .get(NEW_HOME_KEY)
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                )),
                Err(e) => {
                    marker.config_home = false;
                    lines.push(format!("config.json: home not recorded: {e}"));
                }
            }
        }
    }
    if let Some(vault) = vault {
        let key = vault.to_string_lossy().into_owned();
        if !marker.vaults.contains(&key) {
            for folder in vault_folders(vault) {
                lines.extend(migrate_dot_entries(&folder).iter().map(|m| m.to_string()));
            }
            marker.vaults.push(key);
        }
    }
    let _ = std::fs::create_dir_all(support);
    if let Ok(text) = serde_json::to_string_pretty(&marker) {
        if let Err(e) = crate::vault::atomic_write(&marker_path, text.as_bytes()) {
            lines.push(format!("marker not saved: {e}"));
        }
    }
    lines
}

/// The run-at-login LaunchAgent: an old one is replaced by the new one,
/// and removed only once the new one is registered.
pub(crate) fn migrate_login_item(app: &tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    {
        use tauri_plugin_autostart::ManagerExt;
        if !may_migrate() || !crate::instance::may_change_shared_setup() {
            return;
        }
        let Some(home) = dirs::home_dir() else { return };
        let old = home.join("Library/LaunchAgents").join(OLD_LOGIN_ITEM);
        if !old.exists() {
            return;
        }
        let manager = app.autolaunch();
        if !manager.is_enabled().unwrap_or(false) {
            if let Err(e) = manager.enable() {
                log(&home, &[format!("login item not moved: {e}")]);
                return;
            }
            crate::commands::brand_login_item(app);
        }
        let line = if manager.is_enabled().unwrap_or(false) {
            match std::fs::remove_file(&old) {
                Ok(()) => format!("login item moved; removed {}", old.display()),
                Err(e) => format!("login item moved; {} kept: {e}", old.display()),
            }
        } else {
            "login item not moved: the new one did not register".to_string()
        };
        log(&home, &[line]);
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
    }
}

/// Whether the old lid-closed helper's daemons are still installed.
pub(crate) fn old_lid_helper_installed() -> bool {
    OLD_LID_PLISTS.iter().any(|p| Path::new(p).exists())
}

/// The root command that removes the old lid-closed helper: both daemons
/// unloaded and their plists removed, system sleep turned back on when its
/// marker says it turned it off, then its root folder (only when it is a
/// real root-owned folder). Prefixed to the lid helper's next admin command.
pub(crate) fn old_lid_helper_removal() -> String {
    let root = OLD_LID_ROOT;
    let mark = format!("{root}/lid-closed-sleep-disabled");
    format!(
        "/bin/launchctl bootout system/{} 2>/dev/null; \
         /bin/launchctl bootout system/{} 2>/dev/null; \
         /bin/rm -f '{}' '{}'; \
         if [ -d {root} ] && [ ! -L {root} ] && [ \"$(/usr/bin/stat -f %u {root})\" = 0 ]; then \
         if [ -f {mark} ]; then /usr/bin/pmset -a disablesleep 0 && /bin/rm -f {mark}; fi; \
         /bin/rm -rf {root}/lid-closed-armed; \
         /bin/rm -f {root}/lid-closed-last-pass {root}/lid-closed-restore-last-pass; \
         /bin/rmdir {root} 2>/dev/null; fi; true",
        OLD_LID_LABELS[0], OLD_LID_LABELS[1], OLD_LID_PLISTS[0], OLD_LID_PLISTS[1]
    )
}

#[cfg(test)]
#[path = "legacy_names_tests.rs"]
mod tests;
