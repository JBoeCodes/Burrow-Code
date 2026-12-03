//! The one-time move from the app's former name (JBOE-240). Every test runs
//! in its own temp folder with a fake home; nothing reads the real one.

use super::*;
use std::fs;

fn tmp() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let real = fs::canonicalize(dir.path()).unwrap();
    (dir, real)
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

#[test]
fn every_app_folder_of_an_old_install_has_a_new_place() {
    let home = Path::new("/Users/someone");
    let data = home.join("Library/Application Support");
    let cache = home.join("Library/Caches");
    let moves = folder_moves(home, &data, &cache);
    let pairs: Vec<(String, String)> = moves
        .iter()
        .map(|(a, b)| {
            (
                a.strip_prefix(home).unwrap().to_string_lossy().into_owned(),
                b.strip_prefix(home).unwrap().to_string_lossy().into_owned(),
            )
        })
        .collect();
    let has = |from: &str, to: &str| pairs.contains(&(from.to_string(), to.to_string()));
    assert!(has(
        "Library/Application Support/com.hollow.app",
        "Library/Application Support/com.burrow.app"
    ));
    assert!(has(
        "Library/Application Support/Hollow",
        "Library/Application Support/Burrow"
    ));
    assert!(has("Library/Caches/hollow", "Library/Caches/burrow"));
    assert!(has(
        "Library/Caches/com.hollow.app",
        "Library/Caches/com.burrow.app"
    ));
    assert!(has("Library/Logs/Hollow", "Library/Logs/Burrow"));
    assert!(has(
        "Library/WebKit/com.hollow.app",
        "Library/WebKit/com.burrow.app"
    ));
    assert!(has(
        "Library/HTTPStorages/com.hollow.app",
        "Library/HTTPStorages/com.burrow.app"
    ));
    assert!(has(".config/Hollow", ".config/Burrow"));
    assert!(has(".cache/hollow", ".cache/burrow"));
    // Linux: data is ~/.local/share and the cache ~/.cache; no duplicates.
    let linux = folder_moves(home, &home.join(".local/share"), &home.join(".cache"));
    let mut froms: Vec<_> = linux.iter().map(|(a, _)| a.clone()).collect();
    froms.sort();
    froms.dedup();
    assert_eq!(froms.len(), linux.len());
    assert!(linux
        .iter()
        .any(|(a, _)| a == &home.join(".local/share/com.hollow.app")));
}

#[test]
fn a_folder_moves_whole_when_the_new_name_is_free_and_again_is_a_no_op() {
    let (_t, root) = tmp();
    let old = root.join("Application Support/Hollow");
    let new = root.join("Application Support/Burrow");
    write(&old.join("config.json"), "{}");
    write(&old.join("Sessions/a.db"), "rows");
    let lines = run_folder_moves(&[(old.clone(), new.clone())]);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("moved "), "{lines:?}");
    assert!(!old.exists());
    assert_eq!(read(&new.join("Sessions/a.db")), "rows");
    assert!(run_folder_moves(&[(old, new)]).is_empty(), "idempotent");
}

#[test]
fn nothing_under_the_new_name_is_overwritten_and_old_data_stays_unless_it_moved() {
    let (_t, root) = tmp();
    let old = root.join("Hollow");
    let new = root.join("Burrow");
    write(&old.join("config.json"), "old config");
    write(&old.join("themes/a.json"), "theme");
    write(&new.join("config.json"), "new config");
    write(&new.join("SearchIndex/x"), "index");
    let moved = move_entry(&old, &new).unwrap();
    assert_eq!(
        moved,
        Moved::Merged {
            from: old.clone(),
            to: new.clone(),
            moved: vec!["themes".into()],
            kept: vec!["config.json".into()],
        }
    );
    assert_eq!(read(&new.join("config.json")), "new config");
    assert_eq!(
        read(&old.join("config.json")),
        "old config",
        "kept, not deleted"
    );
    assert_eq!(read(&new.join("themes/a.json")), "theme");
    assert_eq!(read(&new.join("SearchIndex/x")), "index");
    // A file meeting a file: both stay as they are.
    let (a, b) = (root.join("a.plist"), root.join("b.plist"));
    write(&a, "old");
    write(&b, "new");
    assert!(
        matches!(move_entry(&a, &b), Some(Moved::Merged { ref moved, .. }) if moved.is_empty())
    );
    assert_eq!((read(&a), read(&b)), ("old".into(), "new".into()));
    // Once every child moved, the emptied old folder goes.
    fs::remove_file(old.join("config.json")).unwrap();
    assert!(move_entry(&old, &new).is_some());
    assert!(!old.exists());
}

#[test]
fn dot_entries_are_renamed_in_place_without_clobbering() {
    let (_t, root) = tmp();
    write(&root.join(".hollow/setup.sh"), "echo");
    write(&root.join(".hollow-history/objects/1"), "v1");
    write(&root.join(".hollow-attachments/a.png"), "png");
    write(&root.join(".hollow-sync/inbox.json"), "[]");
    write(&root.join(".hollowignore"), "node_modules\n");
    write(&root.join(".hollow-health.jsonl"), "{}\n");
    write(&root.join(".burrow-sync/inbox.json"), "[\"new\"]");
    write(&root.join("notes.md"), "hollow in prose is left alone");
    let moved = migrate_dot_entries(&root, false);
    assert_eq!(moved.len(), 5, "{moved:?}");
    assert_eq!(read(&root.join(".burrow/setup.sh")), "echo");
    assert_eq!(read(&root.join(".burrow-history/objects/1")), "v1");
    // The attachments folder keeps its name: links point into it.
    assert_eq!(read(&root.join(ATTACHMENTS_DIR).join("a.png")), "png");
    assert!(!root.join(".burrow-attachments").exists());
    assert_eq!(read(&root.join(".burrowignore")), "node_modules\n");
    assert_eq!(read(&root.join(".burrow-health.jsonl")), "{}\n");
    // Both had inbox.json: the new one stays, the old one is kept.
    assert_eq!(read(&root.join(".burrow-sync/inbox.json")), "[\"new\"]");
    assert_eq!(read(&root.join(".hollow-sync/inbox.json")), "[]");
    assert_eq!(
        read(&root.join("notes.md")),
        "hollow in prose is left alone"
    );
    assert!(!root.join(".hollow").exists());
    assert!(moved.iter().any(|m| !complete(m)), "the clash is not done");
    // Again: only the folder that could not be emptied is looked at.
    let again = migrate_dot_entries(&root, false);
    assert_eq!(again.len(), 1);
    assert!(matches!(&again[0], Moved::Merged { moved, .. } if moved.is_empty()));
}

fn git(dir: &Path, args: &[&str]) {
    let ok = std::process::Command::new("git")
        .args(["-c", "core.fsmonitor=false", "-C"])
        .arg(dir)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?}");
}

#[test]
fn a_linked_repositorys_tracked_files_keep_their_names() {
    let (_t, repo) = tmp();
    git(&repo, &["init", "-q"]);
    write(&repo.join(".hollowignore"), "private.md\n");
    write(&repo.join(".hollow/setup.sh"), "echo hi\n");
    write(&repo.join(".hollow/results.json"), "{}");
    write(&repo.join(".hollow/runs/r1.json"), "{}");
    write(&repo.join(".hollow-sync/inbox.json"), "[]");
    git(&repo, &["add", ".hollowignore", ".hollow/setup.sh"]);
    let moved = migrate_dot_entries(&repo, true);
    assert_eq!(moved.len(), 3, "{moved:?}");
    assert!(moved.iter().all(complete), "{moved:?}");
    // Tracked: the repository's own files, left where they are.
    assert!(repo.join(".hollowignore").exists());
    assert!(repo.join(".hollow/setup.sh").exists());
    // Untracked files in the same folder move one by one, paths kept.
    assert_eq!(read(&repo.join(".burrow/results.json")), "{}");
    assert_eq!(read(&repo.join(".burrow/runs/r1.json")), "{}");
    assert!(!repo.join(".hollow/results.json").exists());
    assert!(repo.join(".burrow-sync/inbox.json").exists());
    // Outside a repository, or for the app's own folders, everything moves.
    assert_eq!(migrate_dot_entries(&repo, false).len(), 2);
}

#[test]
fn when_git_cannot_answer_inside_a_repository_nothing_moves_until_it_can() {
    let (_t, repo) = tmp();
    // A `.git` git refuses: the folder is a repository nobody can read.
    write(&repo.join(".git"), "gitdir: /nowhere/at/all\n");
    write(&repo.join(".hollow/setup.sh"), "echo hi\n");
    let moved = migrate_dot_entries(&repo, true);
    assert!(matches!(&moved[..], [Moved::Skipped { .. }]), "{moved:?}");
    assert!(!complete(&moved[0]), "tried again next launch");
    assert!(repo.join(".hollow/setup.sh").exists());
    assert!(!repo.join(".burrow").exists());
    // Not in a repository at all: git's refusal means nothing is tracked.
    let (_u, plain) = tmp();
    write(&plain.join(".hollow/x"), "x");
    assert!(matches!(
        &migrate_dot_entries(&plain, true)[..],
        [Moved::Renamed { .. }]
    ));
}

#[test]
fn the_old_home_key_becomes_the_new_one_with_its_links_resolved() {
    let (_t, home) = tmp();
    // A value that does not resolve is kept as written.
    let map = serde_json::json!({"vaultPath": "/v", "hollowHome": "/Users/x/Gone"});
    let HomeStep::Record(new) = migrate_config_home(map.as_object().unwrap(), &home) else {
        panic!("recorded")
    };
    assert_eq!(new["burrowHome"], "/Users/x/Gone");
    assert!(!new.contains_key("hollowHome"));
    // An explicit old home that is a link records its real folder.
    fs::create_dir_all(home.join("Real")).unwrap();
    std::os::unix::fs::symlink(home.join("Real"), home.join("Alias")).unwrap();
    let map = serde_json::json!({"hollowHome": home.join("Alias").to_string_lossy()});
    let HomeStep::Record(new) = migrate_config_home(map.as_object().unwrap(), &home) else {
        panic!("recorded")
    };
    assert_eq!(
        new["burrowHome"],
        home.join("Real").to_string_lossy().as_ref()
    );
    // A config that already names the new key keeps it.
    let both = serde_json::json!({"hollowHome": "/old", "burrowHome": "/kept"});
    let HomeStep::Record(new) = migrate_config_home(both.as_object().unwrap(), &home) else {
        panic!("recorded")
    };
    assert_eq!(new["burrowHome"], "/kept");
    assert!(!new.contains_key("hollowHome"));
}

#[test]
fn the_default_home_is_recorded_so_it_survives_the_folder_flip() {
    let (_t, home) = tmp();
    let map = serde_json::json!({"vaultPath": "/v"});
    let map = map.as_object().unwrap();
    // No old default folder yet: nothing recorded, tried again next launch.
    assert_eq!(migrate_config_home(map, &home), HomeStep::NotYet);
    // A Mac set up this way: the real folder has the old name and
    // `~/Workspace` links to it. The link is recorded: it outlives the flip.
    fs::create_dir_all(home.join("Hollow")).unwrap();
    std::os::unix::fs::symlink(home.join("Hollow"), home.join("Workspace")).unwrap();
    let HomeStep::Record(new) = migrate_config_home(map, &home) else {
        panic!("recorded")
    };
    assert_eq!(
        new["burrowHome"],
        home.join("Workspace").to_string_lossy().as_ref()
    );
    // After the flip: `~/Workspace` is real and `~/Hollow` links to it.
    fs::remove_file(home.join("Workspace")).unwrap();
    fs::rename(home.join("Hollow"), home.join("Workspace")).unwrap();
    std::os::unix::fs::symlink(home.join("Workspace"), home.join("Hollow")).unwrap();
    let HomeStep::Record(new) = migrate_config_home(map, &home) else {
        panic!("recorded")
    };
    assert_eq!(
        new["burrowHome"],
        home.join("Workspace").to_string_lossy().as_ref()
    );
    // A real old-name folder with no link to it is recorded as it is.
    fs::remove_file(home.join("Hollow")).unwrap();
    fs::rename(home.join("Workspace"), home.join("Hollow")).unwrap();
    let HomeStep::Record(new) = migrate_config_home(map, &home) else {
        panic!("recorded")
    };
    assert_eq!(
        new["burrowHome"],
        home.join("Hollow").to_string_lossy().as_ref()
    );
    // An explicit home is never replaced.
    let set = serde_json::json!({"burrowHome": "/mine"});
    assert_eq!(
        migrate_config_home(set.as_object().unwrap(), &home),
        HomeStep::AlreadySet
    );
}

fn config_with(path: &Path, vault: &Path) {
    write(path, &format!("{{\"vaultPath\": \"{}\"}}", vault.display()));
}

#[test]
fn after_boot_records_the_home_moves_dot_entries_once_and_never_again() {
    let (_t, root) = tmp();
    let home = root.join("home");
    let support = root.join("support");
    let vault = root.join("vault");
    let config = support.join("config.json");
    fs::create_dir_all(home.join("Hollow")).unwrap();
    config_with(&config, &vault);
    write(&vault.join(".hollow/extracted.json"), "{}");
    write(
        &vault.join("workspaces/w-1/.hollow-attachments/a.png"),
        "png",
    );

    let lines = after_boot_in(&home, &support, &config, Some(&vault));
    assert_eq!(lines.len(), 2, "{lines:?}");
    let saved: serde_json::Value = serde_json::from_str(&read(&config)).unwrap();
    assert_eq!(
        saved["burrowHome"],
        home.join("Hollow").to_string_lossy().as_ref()
    );
    assert!(vault.join(".burrow/extracted.json").exists());
    assert!(vault
        .join("workspaces/w-1")
        .join(ATTACHMENTS_DIR)
        .join("a.png")
        .exists());

    // The person changes their home back to the default and an old dot
    // folder appears again: neither step runs a second time.
    config_with(&config, &vault);
    write(&vault.join(".hollow-sync/x"), "x");
    assert!(after_boot_in(&home, &support, &config, Some(&vault)).is_empty());
    let saved: serde_json::Value = serde_json::from_str(&read(&config)).unwrap();
    assert!(saved.get("burrowHome").is_none());
    assert!(vault.join(".hollow-sync/x").exists());
}

#[test]
fn a_missing_old_home_is_not_marked_done_and_is_recorded_once_it_appears() {
    let (_t, root) = tmp();
    let (home, support) = (root.join("home"), root.join("support"));
    fs::create_dir_all(&home).unwrap();
    let config = support.join("config.json");
    config_with(&config, &root.join("vault"));
    assert!(after_boot_in(&home, &support, &config, None).is_empty());
    let marker = read(&support.join(MARKER));
    assert!(marker.contains("\"configHome\": false"), "{marker}");
    fs::create_dir_all(home.join("Hollow")).unwrap();
    let lines = after_boot_in(&home, &support, &config, None);
    assert_eq!(lines.len(), 1, "{lines:?}");
    // The recorded home goes away: a warning, never a silent fallback.
    fs::remove_dir(home.join("Hollow")).unwrap();
    let lines = after_boot_in(&home, &support, &config, None);
    assert!(lines[0].contains("no longer exists"), "{lines:?}");
}

#[test]
fn a_vault_whose_moves_did_not_all_finish_is_tried_again() {
    let (_t, root) = tmp();
    let (home, support, vault) = (root.join("home"), root.join("support"), root.join("vault"));
    fs::create_dir_all(&home).unwrap();
    let config = support.join("config.json");
    config_with(&config, &vault);
    // A file where the new folder would go: the move is kept back.
    write(&vault.join(".hollow-sync/x"), "x");
    write(&vault.join(".burrow-sync"), "in the way");
    let lines = after_boot_in(&home, &support, &config, Some(&vault));
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(!read(&support.join(MARKER)).contains(&*vault.to_string_lossy()));
    // Cleared up: the next launch finishes it and only then marks the vault.
    fs::remove_file(vault.join(".burrow-sync")).unwrap();
    let lines = after_boot_in(&home, &support, &config, Some(&vault));
    assert!(lines[0].starts_with("moved "), "{lines:?}");
    assert!(vault.join(".burrow-sync/x").exists());
    assert!(read(&support.join(MARKER)).contains(&*vault.to_string_lossy()));
}

/// The paths the boot stage works on, all inside one temp folder.
fn boot_dirs(root: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let home = root.join("home");
    let data = home.join("Library/Application Support");
    let cache = home.join("Library/Caches");
    fs::create_dir_all(&data).unwrap();
    (home, data, cache)
}

#[test]
fn the_first_launch_drops_the_old_lock_beside_the_new_one_and_is_quiet_after() {
    let (_t, root) = tmp();
    let (home, data, cache) = boot_dirs(&root);
    // The launch already took the new lock before the migration ran.
    write(&data.join("com.burrow.app/gui.lock"), "");
    write(&data.join("com.hollow.app/gui.lock"), "");
    write(&data.join("com.hollow.app/agent-settings.json"), "{}");
    assert_eq!(before_boot_in(&home, &data, &cache), Ok(()));
    assert!(!data.join("com.hollow.app").exists(), "nothing left behind");
    assert!(data.join("com.burrow.app/agent-settings.json").exists());
    let moves = folder_moves(&home, &data, &cache);
    assert!(
        run_folder_moves(&moves).is_empty(),
        "nothing to log next time"
    );
}

#[test]
fn nothing_moves_while_the_old_app_holds_its_lock() {
    let (_t, root) = tmp();
    let (home, data, cache) = boot_dirs(&root);
    let lock = data.join("com.hollow.app/gui.lock");
    write(&lock, "");
    write(&data.join("Hollow/config.json"), "{}");
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&lock)
        .unwrap();
    let held = crate::flock::HeldLock::try_take(file).unwrap();
    let why = before_boot_in(&home, &data, &cache).unwrap_err();
    assert!(why.contains("Quit it"), "{why}");
    assert!(data.join("Hollow/config.json").exists(), "nothing moved");
    assert!(!data.join("Burrow").exists());
    drop(held);
    assert_eq!(before_boot_in(&home, &data, &cache), Ok(()));
    assert!(data.join("Burrow/config.json").exists());
}

#[test]
fn a_config_that_could_not_move_stops_the_launch_instead_of_starting_setup() {
    let (_t, root) = tmp();
    let (home, data, cache) = boot_dirs(&root);
    write(&data.join("Hollow/config.json"), "{\"vaultPath\": \"/v\"}");
    // Something that is not a folder holds the new name: the folder stays.
    write(&data.join("Burrow"), "in the way");
    let why = before_boot_in(&home, &data, &cache).unwrap_err();
    assert!(why.contains("did not open"), "{why}");
    assert!(data.join("Hollow/config.json").exists(), "nothing deleted");
}

#[test]
fn only_an_installed_build_migrates() {
    if cfg!(target_os = "macos") {
        let exe = Path::new("/Applications/Burrow.app/Contents/MacOS/burrow");
        assert!(installed_build(Some(crate::instance::EVERYDAY_ID), exe));
        assert!(!installed_build(
            None,
            Path::new("/w/src-tauri/target/debug/burrow")
        ));
        assert!(!installed_build(Some("com.burrow.app.candidate"), exe));
        // A bundle built in a checkout carries the everyday id but is local.
        let local = Path::new("/w/target/release/bundle/macos/Burrow.app/Contents/MacOS/burrow");
        assert!(!installed_build(Some(crate::instance::EVERYDAY_ID), local));
    } else {
        assert!(installed_build(None, Path::new("/usr/bin/burrow")));
        assert!(!installed_build(
            None,
            Path::new("/w/src-tauri/target/debug/burrow")
        ));
    }
}

#[test]
fn old_format_keys_ids_and_block_tags_read_as_todays() {
    let mut value = serde_json::json!({
        "hollowCanvas": 1, "revisions": [{"hollowWrite": true}],
        "hollowSettings": 1, "hollowAnnotations": 1, "other": "hollowCanvas"
    });
    current_keys(&mut value);
    assert_eq!(value["burrowCanvas"], 1);
    assert_eq!(value["revisions"][0]["burrowWrite"], true);
    assert_eq!(value["burrowSettings"], 1);
    assert_eq!(value["burrowAnnotations"], 1);
    assert_eq!(value["other"], "hollowCanvas", "values are never touched");
    assert!(value.get("hollowCanvas").is_none());
    // The new key wins when a file somehow has both.
    let mut both = serde_json::json!({"hollowCanvas": 1, "burrowCanvas": 2});
    current_keys(&mut both);
    assert_eq!(both["burrowCanvas"], 2);

    let raw = br#"{"run":{"changes":[{"path":"a","hollowWrite":true}]}}"#;
    let read: serde_json::Value = serde_json::from_slice(&current_key_bytes(raw)).unwrap();
    assert_eq!(read["run"]["changes"][0]["burrowWrite"], true);
    let new = br#"{"burrowWrite":true}"#;
    assert!(matches!(
        current_key_bytes(new),
        std::borrow::Cow::Borrowed(_)
    ));

    assert_eq!(current_id("hollow_m365").as_deref(), Some("burrow_m365"));
    assert_eq!(current_id("hollow").as_deref(), Some("burrow"));
    assert_eq!(
        current_id("mcp__hollow_vault__search_vault").as_deref(),
        Some("mcp__burrow_vault__search_vault")
    );
    assert_eq!(current_id("burrow_m365"), None);
    assert_eq!(current_id("hollowed"), None);
    assert!(OLD_BLOCK_TAGS.iter().all(|t| t.starts_with("hollow-")));
}

#[test]
fn the_old_lid_helper_removal_names_only_its_own_files() {
    let command = old_lid_helper_removal();
    for label in OLD_LID_LABELS {
        assert!(
            command.contains(&format!("bootout system/{label} ")),
            "{command}"
        );
    }
    for plist in OLD_LID_PLISTS {
        assert!(command.contains(&format!("'{plist}'")), "{command}");
    }
    assert!(command.contains("[ ! -L /var/db/hollow ]"), "{command}");
    assert!(!command.contains("burrow"), "{command}");
    assert!(command.ends_with("true"), "{command}");
}

#[test]
fn a_stored_turn_opening_with_an_old_block_is_stripped_as_todays() {
    for tag in OLD_BLOCK_TAGS {
        let text = format!("<{tag}>agent-facing</{tag}>\n\nWhat the person typed");
        let range = crate::sessions::leading_block(&text, tag).expect(tag);
        assert_eq!(&text[range.end..], "What the person typed", "{tag}");
    }
}
