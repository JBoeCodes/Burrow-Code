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
    let moved = migrate_dot_entries(&root);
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
    // Again: only the folder that could not be emptied is looked at.
    let again = migrate_dot_entries(&root);
    assert_eq!(again.len(), 1);
    assert!(matches!(&again[0], Moved::Merged { moved, .. } if moved.is_empty()));
}

#[test]
fn the_old_home_key_becomes_the_new_one() {
    let (_t, home) = tmp();
    let map = serde_json::json!({"vaultPath": "/v", "hollowHome": "/Users/x/Workspace"});
    let new = migrate_config_home(map.as_object().unwrap(), &home).unwrap();
    assert_eq!(new["burrowHome"], "/Users/x/Workspace");
    assert!(!new.contains_key("hollowHome"));
    // A config that already names the new key keeps it.
    let both = serde_json::json!({"hollowHome": "/old", "burrowHome": "/kept"});
    let new = migrate_config_home(both.as_object().unwrap(), &home).unwrap();
    assert_eq!(new["burrowHome"], "/kept");
    assert!(!new.contains_key("hollowHome"));
}

#[test]
fn an_install_on_the_default_home_records_the_folder_that_exists() {
    let (_t, home) = tmp();
    let map = serde_json::json!({"vaultPath": "/v"});
    let map = map.as_object().unwrap();
    // No old default folder: nothing to record.
    assert_eq!(migrate_config_home(map, &home), None);
    // `~/Hollow` as a link to the real folder: the real folder is recorded.
    fs::create_dir_all(home.join("Workspace")).unwrap();
    std::os::unix::fs::symlink(home.join("Workspace"), home.join("Hollow")).unwrap();
    let new = migrate_config_home(map, &home).unwrap();
    assert_eq!(
        new["burrowHome"],
        home.join("Workspace").to_string_lossy().as_ref()
    );
    // An explicit home is never replaced.
    let set = serde_json::json!({"burrowHome": "/mine"});
    assert_eq!(migrate_config_home(set.as_object().unwrap(), &home), None);
}

#[test]
fn after_boot_records_the_home_moves_dot_entries_once_and_never_again() {
    let (_t, root) = tmp();
    let home = root.join("home");
    let support = root.join("support");
    let vault = root.join("vault");
    let config = support.join("config.json");
    fs::create_dir_all(home.join("Hollow")).unwrap();
    write(
        &config,
        &format!("{{\"vaultPath\": \"{}\"}}", vault.display()),
    );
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
    write(
        &config,
        &format!("{{\"vaultPath\": \"{}\"}}", vault.display()),
    );
    write(&vault.join(".hollow-sync/x"), "x");
    assert!(after_boot_in(&home, &support, &config, Some(&vault)).is_empty());
    let saved: serde_json::Value = serde_json::from_str(&read(&config)).unwrap();
    assert!(saved.get("burrowHome").is_none());
    assert!(vault.join(".hollow-sync/x").exists());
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
