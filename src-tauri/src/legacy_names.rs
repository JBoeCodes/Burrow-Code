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
//!   located (it lives in the old support folder on an old install). It
//!   stops the launch with an alert while the old app holds its lock, and
//!   when an old `config.json` could not move (setup would start over).
//! - [`migrate_after_boot`]: `config.json`'s home key (once recorded) and
//!   the vault's dot entries (once every move finished), with a marker in
//!   the support folder.
//! - [`migrate_login_item`]: the run-at-login LaunchAgent, with the app.
//! - `secret_store` reads [`OLD_SECRET_SERVICE`] when the new bundle item is
//!   missing; [`old_lid_helper_removal`] rides on the lid helper's next admin
//!   prompt.
//!
//! **Read either way, for good.** Old format keys in canvas and review
//! sidecars, settings exports, history manifests and run receipts
//! ([`current_keys`]); old built-in connector ids and workflow tool names
//! ([`current_id`]); a project's old ignore file and setup hook; the old
//! signed prefixes from an iPhone or companion not yet updated; stored turns'
//! old leading blocks ([`OLD_BLOCK_TAGS`]).
//!
//! Only an installed everyday build migrates: never a candidate (review)
//! build, a test bed (`BURROW_CONFIG` or `BURROW_APP_DATA_DIR` set), an
//! unbundled dev binary, or `burrow serve`.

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
/// The signed strings the phone used before the rename. Messages signed
/// with them still verify; Burrow signs and sends only the new ones.
pub(crate) const OLD_ENROLL_PREFIX: &str = "hollow-approval-key-v1";
pub(crate) const OLD_DECISION_PREFIX: &str = "hollow-approval-v1";
pub(crate) const OLD_PAIR_PREFIX: &str = "hollow-pair-v1";
/// Format markers and fields in files the app wrote, old name to new. Read
/// either way; the next save writes the new one.
const OLD_JSON_KEYS: [(&str, &str); 4] = [
    ("hollowCanvas", "burrowCanvas"),
    ("hollowAnnotations", "burrowAnnotations"),
    ("hollowSettings", "burrowSettings"),
    ("hollowWrite", "burrowWrite"),
];
/// The ignore file a project could carry before the rename (read as well as
/// `.burrowignore`) and the setup hook a repository could commit.
pub(crate) const OLD_IGNORE_FILE: &str = ".hollowignore";
pub(crate) const OLD_SETUP_HOOK: &str = ".hollow/setup.sh";
/// The agent-facing blocks a stored turn opens with, as written before the
/// rename (`sessions::leading_blocks` strips them as it does today's).
pub(crate) const OLD_BLOCK_TAGS: [&str; 9] = [
    "hollow-clock",
    "hollow-forwarded",
    "hollow-arrived",
    "hollow-task-packet",
    "hollow-child-finished",
    "hollow-workspace-shared",
    "hollow-visual-guide",
    "hollow-chat-mode",
    "hollow-chat-intent",
];
/// What [`migrate_before_boot`] says when it cannot go on.
const OLD_APP_RUNNING: &str = "The previous version of this app (the one named before the 2026-12-02 rename) is still open. Quit it, then open Burrow again. Nothing was moved.";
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
    /// A folder in a git repository: its untracked files moved one by one
    /// (these, and these kept because the new place was taken); the
    /// `tracked` files are the repository's own and keep their names.
    Split {
        from: PathBuf,
        to: PathBuf,
        moved: Vec<String>,
        kept: Vec<String>,
        tracked: usize,
    },
    /// The repository's own file (git tracks it): it keeps its name.
    LeftTracked { from: PathBuf },
    /// Git could not say what it tracks here: left alone, tried next launch.
    Skipped { from: PathBuf, why: String },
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
            Moved::Split {
                from,
                to,
                moved,
                kept,
                tracked,
            } => write!(
                f,
                "moved the untracked files of {} into {}: {:?}; kept (already there) {:?}; {tracked} tracked file(s) left in place",
                from.display(),
                to.display(),
                moved,
                kept
            ),
            Moved::LeftTracked { from } => {
                write!(f, "left {} in place: its repository tracks it", from.display())
            }
            Moved::Skipped { from, why } => {
                write!(f, "left {} for the next launch: {why}", from.display())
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
        let source = from.join(&name);
        // A lock file is only ever held, never read: the new one stands and
        // the old one goes (the launch takes the new lock before this runs).
        if exists(&target)
            && label.ends_with(".lock")
            && std::fs::symlink_metadata(&source).is_ok_and(|m| m.is_file())
            && std::fs::remove_file(&source).is_ok()
        {
            moved.push(format!("{label} (old lock dropped)"));
            continue;
        }
        if exists(&target) || std::fs::rename(&source, &target).is_err() {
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
        // `~/.config/burrow` (machine.json, slot-remote): the same folder
        // as `Burrow` on a case-insensitive Mac, its own on Linux.
        (
            home.join(".config").join(OLD_CACHE_NAME),
            home.join(".config").join(&caches),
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

/// Whether this process may move anything: the everyday app's installed
/// build, not a review build, a test bed or an unbundled dev binary (which
/// would otherwise move the installed app's real data).
fn may_migrate() -> bool {
    !crate::instance::current().is_candidate()
        && std::env::var_os("BURROW_CONFIG").is_none()
        && std::env::var_os("BURROW_APP_DATA_DIR").is_none()
        && std::env::current_exe().is_ok_and(|exe| {
            installed_build(crate::instance::bundle_identifier(&exe).as_deref(), &exe)
        })
}

/// An installed everyday build: on macOS its bundle says `com.burrow.app`;
/// elsewhere (no bundle) the binary is not inside a cargo `target` folder.
pub(crate) fn installed_build(bundle_id: Option<&str>, exe: &Path) -> bool {
    // A bundle built in a checkout (`target/.../bundle/macos/Burrow.app`)
    // carries the everyday id too, so a cargo `target` folder refuses it.
    let local = exe.components().any(|c| c.as_os_str() == "target");
    let bundled = !cfg!(target_os = "macos") || bundle_id == Some(crate::instance::EVERYDAY_ID);
    bundled && !local
}

/// Whether this launch may move the old Keychain bundle: the same gate as
/// the folders (an installed everyday build) and the old app not running,
/// so a dev run or a test bed never takes credentials from an old app that
/// is still in use. Asked once per process.
pub(crate) fn may_move_secrets() -> bool {
    static ALLOWED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ALLOWED.get_or_init(|| {
        may_migrate()
            && dirs::data_local_dir()
                .or_else(dirs::data_dir)
                .is_some_and(|data| !old_app_running(&data))
    })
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

/// One line in the migration log (the Keychain move uses it).
pub(crate) fn note(line: &str) {
    // Tests never write the real log; they read what was noted instead.
    #[cfg(test)]
    NOTED.with(|n| n.borrow_mut().push(line.to_string()));
    #[cfg(not(test))]
    if let Some(home) = dirs::home_dir() {
        log(&home, &[line.to_string()]);
    }
}

#[cfg(test)]
thread_local! {
    static NOTED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What [`note`] logged on this test's thread, taken.
#[cfg(test)]
pub(crate) fn take_notes() -> Vec<String> {
    NOTED.with(|n| std::mem::take(&mut *n.borrow_mut()))
}

/// Whether the old app holds its single-instance lock (it is running). Opens
/// the lock file without creating it, and never waits.
pub(crate) fn old_app_running(data: &Path) -> bool {
    let path = data.join(OLD_IDENTIFIER).join(crate::launch::LOCK_FILE);
    let Ok(file) = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
    else {
        return false;
    };
    matches!(
        crate::flock::HeldLock::try_take(file),
        Err(std::fs::TryLockError::WouldBlock)
    )
}

/// The app folders, before `config.json` is located. `Err` carries what to
/// tell the person; the launch stops instead of opening the setup wizard
/// beside data it could not move.
pub(crate) fn migrate_before_boot() -> Result<(), String> {
    if !may_migrate() {
        return Ok(());
    }
    let (Some(home), Some(data)) = (
        dirs::home_dir(),
        dirs::data_local_dir().or_else(dirs::data_dir),
    ) else {
        return Ok(());
    };
    let cache = dirs::cache_dir().unwrap_or_else(|| home.join(".cache"));
    before_boot_in(&home, &data, &cache)
}

pub(crate) fn before_boot_in(home: &Path, data: &Path, cache: &Path) -> Result<(), String> {
    if old_app_running(data) {
        log(home, &["the old app is running; nothing moved".into()]);
        return Err(OLD_APP_RUNNING.into());
    }
    let lines = run_folder_moves(&folder_moves(home, data, cache));
    log(home, &lines);
    match stranded_config(home, data) {
        Some(old) => Err(format!(
            "Burrow could not move its settings from {} to their new folder, so it did not open (it would otherwise start setup over). Nothing was deleted. The log is {}.",
            old.display(),
            crate::instance::logs_dir(home)
                .join("name-migration.log")
                .display()
        )),
        None => Ok(()),
    }
}

/// An old `config.json` left behind with no new one to use: its folder did
/// not move cleanly.
fn stranded_config(home: &Path, data: &Path) -> Option<PathBuf> {
    let support = crate::instance::Instance::everyday().support_name();
    [
        (data.join(OLD_SUPPORT_NAME), data.join(&support)),
        (
            home.join(".config").join(OLD_SUPPORT_NAME),
            home.join(".config").join(&support),
        ),
    ]
    .into_iter()
    .map(|(old, new)| (old.join("config.json"), new.join("config.json")))
    .find(|(old, new)| old.is_file() && !new.is_file())
    .map(|(old, _)| old)
}

/// Show `text` before any window exists, then the caller exits.
pub(crate) fn alert(text: &str) {
    eprintln!("[name-migration] {text}");
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("/usr/bin/osascript")
            .arg("-e")
            .arg("on run argv\ndisplay alert \"Burrow can't open yet\" message (item 1 of argv)\nend run")
            .arg(text)
            .status();
    }
}

pub(crate) fn run_folder_moves(moves: &[(PathBuf, PathBuf)]) -> Vec<String> {
    moves
        .iter()
        .filter_map(|(from, to)| move_entry(from, to))
        .map(|m| m.to_string())
        .collect()
}

/// What the home step found.
#[derive(Debug, PartialEq)]
pub(crate) enum HomeStep {
    /// Write this map: the home is now recorded.
    Record(serde_json::Map<String, serde_json::Value>),
    /// `burrowHome` is already set: nothing to do, ever again.
    AlreadySet,
    /// Nothing to record yet (no old home folder resolves): try next launch.
    NotYet,
}

/// The folder to record for `path`, stated so it survives a rename of the
/// folder itself. Its links are resolved. When the real folder still has the
/// old name directly in the home folder and a link there names the same
/// folder (say `~/Workspace` beside `~/Hollow`), the link is recorded,
/// because the old name is the one that goes away. `None` when nothing real
/// is there.
pub(crate) fn stable_home(path: &Path, home: &Path) -> Option<PathBuf> {
    let real = std::fs::canonicalize(path).ok()?;
    if !real.is_dir() {
        return None;
    }
    let real_home = std::fs::canonicalize(home).unwrap_or_else(|_| home.to_path_buf());
    let old_named = real.parent() == Some(real_home.as_path())
        && real.file_name().is_some_and(|n| n == OLD_SUPPORT_NAME);
    if !old_named {
        return Some(real);
    }
    let mut links: Vec<PathBuf> = std::fs::read_dir(home)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_symlink()))
        .map(|e| e.path())
        .filter(|p| std::fs::canonicalize(p).ok().as_ref() == Some(&real))
        .collect();
    links.sort();
    Some(links.into_iter().next().unwrap_or(real))
}

/// `config.json`'s home: an old `hollowHome` becomes `burrowHome` (its
/// value resolved by [`stable_home`], or kept as written when it does not
/// resolve); an install that relied on the default home (`~/Hollow`) gets
/// that folder recorded the same way, so it never switches to the new
/// default (`~/Burrow`).
pub(crate) fn migrate_config_home(
    map: &serde_json::Map<String, serde_json::Value>,
    home: &Path,
) -> HomeStep {
    let mut map = map.clone();
    if let Some(old) = map.remove(OLD_HOME_KEY) {
        if !map.contains_key(NEW_HOME_KEY) {
            let value = old
                .as_str()
                .and_then(|v| stable_home(Path::new(v), home))
                .map(|p| serde_json::json!(p.to_string_lossy()))
                .unwrap_or(old);
            map.insert(NEW_HOME_KEY.into(), value);
        }
        return HomeStep::Record(map);
    }
    if map.contains_key(NEW_HOME_KEY) {
        return HomeStep::AlreadySet;
    }
    match stable_home(&home.join(OLD_SUPPORT_NAME), home) {
        Some(found) => {
            map.insert(
                NEW_HOME_KEY.into(),
                serde_json::json!(found.to_string_lossy()),
            );
            HomeStep::Record(map)
        }
        None => HomeStep::NotYet,
    }
}

/// What git tracks under `name` in `dir`.
#[derive(Debug, PartialEq)]
enum Tracked {
    /// Nothing (or `dir` is in no repository).
    Nothing,
    /// These paths, relative to `dir`.
    These(std::collections::BTreeSet<PathBuf>),
    /// Git is missing or refused inside a repository: nothing is known.
    Unknown(String),
}

/// Whether `dir` or a folder above it holds a `.git`.
fn in_repository(dir: &Path) -> bool {
    dir.ancestors().any(|d| exists(&d.join(".git")))
}

/// What a git repository at `dir` tracks under `name`: such files are the
/// repository's own (a committed ignore file or setup hook), so renaming
/// them would show as a deletion. Never asks git's fsmonitor (a stalled
/// daemon would stall the launch).
fn tracked_in_git(dir: &Path, name: &str) -> Tracked {
    let output = std::process::Command::new("git")
        .arg("-c")
        .arg("core.fsmonitor=false")
        .arg("-C")
        .arg(dir)
        .args(["ls-files", "-z", "--", name])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output();
    match output {
        Ok(o) if o.status.success() => {
            let paths: std::collections::BTreeSet<PathBuf> = o
                .stdout
                .split(|b| *b == 0)
                .filter(|p| !p.is_empty())
                .map(|p| PathBuf::from(String::from_utf8_lossy(p).into_owned()))
                .collect();
            if paths.is_empty() {
                Tracked::Nothing
            } else {
                Tracked::These(paths)
            }
        }
        _ if !in_repository(dir) => Tracked::Nothing,
        Ok(_) => Tracked::Unknown("git refused to list what it tracks".into()),
        Err(e) => Tracked::Unknown(format!("git could not run ({e})")),
    }
}

/// Every file (or link) below `root`, relative to `base`, folders walked.
fn files_below(root: &Path, base: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            files_below(&path, base, out);
        } else if let Ok(rel) = path.strip_prefix(base) {
            out.push(rel.to_path_buf());
        }
    }
}

/// Move the untracked files of `name` (a folder in `dir`) one by one into
/// `new`, keeping their paths inside it; tracked files stay.
fn split_move(
    dir: &Path,
    name: &str,
    new: &str,
    tracked: &std::collections::BTreeSet<PathBuf>,
) -> Moved {
    let (from, to) = (dir.join(name), dir.join(new));
    let mut files = Vec::new();
    files_below(&from, dir, &mut files);
    files.sort();
    let (mut moved, mut kept, mut left) = (Vec::new(), Vec::new(), 0);
    for rel in files {
        if tracked.contains(&rel) {
            left += 1;
            continue;
        }
        let Ok(inside) = rel.strip_prefix(name) else {
            continue;
        };
        let target = to.join(inside);
        let label = inside.to_string_lossy().into_owned();
        let placed = !exists(&target)
            && target
                .parent()
                .is_none_or(|p| std::fs::create_dir_all(p).is_ok())
            && std::fs::rename(dir.join(&rel), &target).is_ok();
        if placed {
            moved.push(label);
        } else {
            kept.push(label);
        }
    }
    Moved::Split {
        from,
        to,
        moved,
        kept,
        tracked: left,
    }
}

/// Rename every `.hollow*` entry directly in `dir` to `.burrow*`, except the
/// attachments folder. With `respect_git`, what git tracks keeps its name:
/// a tracked file stays, a folder holding tracked files has only its
/// untracked files moved, and when git cannot answer inside a repository
/// the entry is left for the next launch.
pub(crate) fn migrate_dot_entries(dir: &Path, respect_git: bool) -> Vec<Moved> {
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
            let from = dir.join(name);
            let tracked = if respect_git {
                tracked_in_git(dir, name)
            } else {
                Tracked::Nothing
            };
            match tracked {
                Tracked::Nothing => move_entry(&from, &dir.join(new)),
                Tracked::Unknown(why) => Some(Moved::Skipped { from, why }),
                Tracked::These(_) if !from.is_dir() => Some(Moved::LeftTracked { from }),
                Tracked::These(paths) => Some(split_move(dir, name, &new, &paths)),
            }
        })
        .collect()
}

/// Whether a step finished: nothing failed and nothing was kept back.
fn complete(m: &Moved) -> bool {
    match m {
        Moved::Renamed { .. } => true,
        Moved::Merged { kept, .. } => kept.is_empty(),
        Moved::Split { kept, .. } => kept.is_empty(),
        Moved::LeftTracked { .. } => true,
        Moved::Failed { .. } | Moved::Skipped { .. } => false,
    }
}

/// The folders a vault's dot entries may be in, each with whether git's
/// tracked files there are left alone: the vault and each workspace folder
/// (the app's own, renamed whatever git says) and each workspace's own
/// folder outside them (a linked project or worktree: its tracked files are
/// the repository's).
fn vault_folders(vault: &Path) -> Vec<(PathBuf, bool)> {
    let mut out = vec![(vault.to_path_buf(), false)];
    if let Ok(entries) = std::fs::read_dir(vault.join("workspaces")) {
        out.extend(
            entries
                .flatten()
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| (e.path(), false)),
        );
    }
    if let Ok(list) = crate::workspaces::list(vault) {
        out.extend(
            list.into_iter()
                .map(|w| PathBuf::from(w.cwd))
                .filter(|p| !p.starts_with(vault))
                .map(|p| (p, true)),
        );
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|(p, _)| !p.as_os_str().is_empty() && seen.insert(p.clone()));
    out
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Marker {
    /// The home is recorded (or was already set).
    #[serde(default)]
    config_home: bool,
    /// The home this step recorded, to warn when it later stops existing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    recorded_home: Option<String>,
    /// Vaults whose every dot entry moved.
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
    if let Some(map) = &config {
        if marker.config_home {
            let current = map.get(NEW_HOME_KEY).and_then(|v| v.as_str());
            if let Some(recorded) = marker.recorded_home.as_deref() {
                if current == Some(recorded) && !Path::new(recorded).exists() {
                    lines.push(format!(
                        "config.json: the recorded home {recorded} no longer exists; set it in Settings, Burrow folder"
                    ));
                }
            }
        } else {
            match migrate_config_home(map, home) {
                HomeStep::Record(new) => {
                    let sorted: std::collections::BTreeMap<_, _> = new.into_iter().collect();
                    let value = sorted
                        .get(NEW_HOME_KEY)
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    match crate::setup::publish_config(config_path, &sorted) {
                        Ok(()) => {
                            marker.config_home = true;
                            marker.recorded_home = Some(value.clone());
                            lines.push(format!("config.json: home recorded as {value}"));
                        }
                        Err(e) => lines.push(format!("config.json: home not recorded: {e}")),
                    }
                }
                HomeStep::AlreadySet => marker.config_home = true,
                HomeStep::NotYet => {}
            }
        }
    }
    if let Some(vault) = vault {
        let key = vault.to_string_lossy().into_owned();
        if !marker.vaults.contains(&key) {
            let mut done = true;
            for (folder, respect_git) in vault_folders(vault) {
                for m in migrate_dot_entries(&folder, respect_git) {
                    done &= complete(&m);
                    lines.push(m.to_string());
                }
            }
            if done {
                marker.vaults.push(key);
            }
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

/// A JSON value with every old format key renamed to the new one, at any
/// depth (a canvas or review sidecar, a settings export).
pub(crate) fn current_keys(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (old, new) in OLD_JSON_KEYS {
                if let Some(v) = map.remove(old) {
                    map.entry(new).or_insert(v);
                }
            }
            map.values_mut().for_each(current_keys);
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(current_keys),
        _ => {}
    }
}

/// JSON bytes with every old format key renamed (a history run manifest, the
/// run receipts), for a reader that deserializes straight into a struct.
/// Borrowed unchanged when the old name is absent, the common case.
pub(crate) fn current_key_bytes(bytes: &[u8]) -> std::borrow::Cow<'_, [u8]> {
    let needle = b"\"hollow";
    if !bytes.windows(needle.len()).any(|w| w == needle) {
        return std::borrow::Cow::Borrowed(bytes);
    }
    match serde_json::from_slice::<serde_json::Value>(bytes) {
        Ok(mut value) => {
            current_keys(&mut value);
            serde_json::to_vec(&value)
                .map(std::borrow::Cow::Owned)
                .unwrap_or(std::borrow::Cow::Borrowed(bytes))
        }
        Err(_) => std::borrow::Cow::Borrowed(bytes),
    }
}

/// A stored id or tool name under today's name: a built-in connector or
/// MCP server (`hollow_m365`), a tool (`mcp__hollow_vault__search_vault`)
/// or an origin (`hollow`). `None` when it never had the old name.
pub(crate) fn current_id(id: &str) -> Option<String> {
    if id == "hollow" {
        return Some("burrow".into());
    }
    if let Some(rest) = id.strip_prefix("mcp__hollow_") {
        return Some(format!("mcp__burrow_{rest}"));
    }
    id.strip_prefix("hollow_")
        .map(|rest| format!("burrow_{rest}"))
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

/// A format key's old spelling, for other modules' tests of old files.
#[cfg(test)]
pub(crate) fn old_json_key(new: &str) -> &'static str {
    OLD_JSON_KEYS
        .iter()
        .find(|(_, n)| *n == new)
        .map(|(old, _)| *old)
        .expect("a renamed key")
}

/// An id's old spelling (`burrow_m365` as it was saved), for tests.
#[cfg(test)]
pub(crate) fn old_id(new: &str) -> String {
    new.replacen("burrow", "hollow", 1)
}

#[cfg(test)]
#[path = "legacy_names_tests.rs"]
mod tests;
