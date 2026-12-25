use serde::Serialize;
use serde_json;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use uuid::Uuid;

use crate::models::account::{classify_lock_reason, forbidden_model_scope, AccountLockKind};
use crate::models::{
    Account, AccountBanInfo, AccountIndex, AccountSummary, DeviceProfile, DeviceProfileVersion,
    QuotaData, TokenData,
};
use crate::modules;
use once_cell::sync::Lazy;
use std::sync::{Mutex, OnceLock, RwLock};

/// Global per-account lock to prevent concurrent write collisions on the same account JSON file
static ACCOUNT_FILE_LOCKS: Lazy<Mutex<HashMap<String, Arc<Mutex<()>>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

fn get_account_lock(account_id: &str) -> Arc<Mutex<()>> {
    let mut locks = ACCOUNT_FILE_LOCKS.lock().unwrap_or_else(|e| e.into_inner());
    locks
        .entry(account_id.to_string())
        .or_insert_with(|| Arc::new(Mutex::new(())))
        .clone()
}

#[cfg(test)]
pub(crate) static SHARED_TEST_ENV_LOCK: Lazy<std::sync::Mutex<()>> =
    Lazy::new(|| std::sync::Mutex::new(()));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_app_overrides_the_detected_account_only_when_managed() {
        let accounts: Vec<crate::models::AccountSummary> = serde_json::from_value(serde_json::json!([
            {"id": "pro", "email": "pro@example.test", "name": null, "created_at": 0, "last_used": 0},
            {"id": "free", "email": "Free@example.test", "name": null, "created_at": 0, "last_used": 0}
        ]))
        .unwrap();
        let mut status = crate::models::ActiveClientsStatus {
            classic_account_id: Some("pro".into()),
            agy_account_id: Some("pro".into()),
            ..Default::default()
        };
        apply_live_sign_in(&mut status, "unknown@example.test", &accounts);
        assert_eq!(status.classic_account_id.as_deref(), Some("pro"));
        apply_live_sign_in(&mut status, "free@example.test", &accounts);
        assert_eq!(status.classic_account_id.as_deref(), Some("free"));
        assert_eq!(status.classic_email.as_deref(), Some("Free@example.test"));
        assert_eq!(status.agy_account_id.as_deref(), Some("pro"));
    }
    use std::collections::HashSet;

    // Share the global env mutex across all tests touching ABV_DATA_DIR
    static TEST_MUTEX: &Lazy<std::sync::Mutex<()>> = &SHARED_TEST_ENV_LOCK;

    struct TestDataDir {
        path: PathBuf,
    }

    // Two directories created within the same millisecond used to get the same name; the
    // counter makes every TestDataDir distinct.
    static TEST_DATA_DIR_SEQ: std::sync::atomic::AtomicUsize =
        std::sync::atomic::AtomicUsize::new(0);

    impl TestDataDir {
        fn new() -> Self {
            let temp_path = std::env::temp_dir().join(format!(
                "antigravity_test_{}_{}_{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_millis(),
                TEST_DATA_DIR_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            fs::create_dir_all(&temp_path).expect("Failed to create temp dir");

            Self { path: temp_path }
        }

        fn path(&self) -> &PathBuf {
            &self.path
        }
    }

    impl Drop for TestDataDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    /// Helper to write corrupted content to accounts.json
    fn write_corrupted_index(path: &PathBuf, content: &[u8]) {
        let index_path = path.join("accounts.json");
        fs::write(&index_path, content).expect("Failed to write corrupted index");
    }

    /// Helper to create a valid account file in accounts/ directory
    fn create_account_file(path: &PathBuf, account_id: &str, email: &str) {
        let accounts_dir = path.join("accounts");
        fs::create_dir_all(&accounts_dir).expect("Failed to create accounts dir");

        let account = Account::new(
            account_id.to_string(),
            email.to_string(),
            TokenData::new(
                "test_access_token".to_string(),
                "test_refresh_token".to_string(),
                3600,
                Some(email.to_string()),
                None,
                None,
                true,
                None,
            ),
        );

        let content = serde_json::to_string_pretty(&account).expect("Failed to serialize account");
        let account_path = accounts_dir.join(format!("{}.json", account_id));
        fs::write(&account_path, content).expect("Failed to write account file");
    }

    #[test]
    fn test_normalize_data_dir_path_strips_windows_prefix() {
        assert_eq!(
            format_data_dir_path(Path::new(r"\\?\F:\antigravity-tools-data")),
            r"F:\antigravity-tools-data"
        );
        assert_eq!(
            format_data_dir_path(Path::new(r"\\?\UNC\server\share\data")),
            r"\\server\share\data"
        );
        assert_eq!(format_data_dir_path(Path::new("//?/C:/data")), "C:/data");
        assert_eq!(format_data_dir_path(Path::new("/app/data")), "/app/data");
        assert_eq!(
            format_data_dir_path(Path::new(r"F:\antigravity-tools-data")),
            r"F:\antigravity-tools-data"
        );
    }

    #[test]
    fn test_nested_dir_detected_when_destination_does_not_exist_yet() {
        let outer = TestDataDir::new();
        let outer_name = outer.path().file_name().unwrap().to_owned();
        // Same directory as `outer/moved`, spelled through a missing sibling and `..`, so
        // it only matches `outer` once the missing part is resolved.
        let inner = outer
            .path()
            .parent()
            .unwrap()
            .join("antigravity_missing_sibling")
            .join("..")
            .join(outer_name)
            .join("moved");
        assert!(!inner.exists());
        assert!(
            is_nested_data_dir(&inner, outer.path()).unwrap(),
            "a not-yet-existing destination inside the source must be seen as nested"
        );
    }

    /// Directory link `link` -> `target` without needing elevation (a junction on
    /// Windows, a symlink elsewhere). `false` when the platform refuses, so a test can skip.
    fn make_dir_link(link: &Path, target: &Path) -> bool {
        #[cfg(windows)]
        {
            std::process::Command::new("cmd")
                .arg("/C")
                .arg("mklink")
                .arg("/J")
                .arg(link)
                .arg(target)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(target, link).is_ok()
        }
        #[cfg(not(any(windows, unix)))]
        {
            let _ = (link, target);
            false
        }
    }

    #[test]
    fn test_path_resolution_only_treats_not_found_as_missing() {
        let base = TestDataDir::new();
        let missing = base.path().join("not").join("there").join("yet");
        // A genuinely missing tail still resolves: deepest existing ancestor + the tail.
        let resolved = resolve_existing_path(&missing).expect("a missing path is not an error");
        assert!(resolved.ends_with(Path::new("not").join("there").join("yet")));

        // An error that is not "missing" (here an invalid name with an embedded NUL) says
        // nothing about whether the path exists. It used to be swallowed and the textual
        // spelling compared instead; it must now surface, so no nesting verdict is invented.
        let unresolvable = base.path().join("bad\0name").join("child");
        assert!(resolve_existing_path(&unresolvable).is_err());
        assert!(path_compare_key(&unresolvable).is_err());
        assert!(is_nested_data_dir(&unresolvable, base.path()).is_err());
        assert!(paths_equivalent(&unresolvable, base.path()).is_err());
    }

    #[test]
    fn test_copy_dir_recursive_refuses_when_the_destination_cannot_be_resolved() {
        let src = TestDataDir::new();
        fs::write(src.path().join("marker.txt"), "hello").unwrap();
        let dst = src.path().join("..").join("bad\0name");

        let err = copy_dir_recursive(src.path(), &dst).expect_err("must refuse");
        assert!(err.contains("无法解析"), "unexpected error: {err}");
        assert_eq!(
            fs::read_to_string(src.path().join("marker.txt")).unwrap(),
            "hello"
        );
        assert_eq!(
            fs::read_dir(src.path()).unwrap().count(),
            1,
            "nothing may be created before the refusal"
        );
    }

    #[test]
    fn test_directory_identity_sees_through_a_second_spelling() {
        let base = TestDataDir::new();
        let real = base.path().join("real");
        let other = base.path().join("other");
        fs::create_dir_all(&real).unwrap();
        fs::create_dir_all(&other).unwrap();
        let alias = base.path().join("alias");
        if !make_dir_link(&alias, &real) {
            eprintln!("SKIPPED test_directory_identity_sees_through_a_second_spelling: cannot create a directory link here (this run did NOT verify link aliases)");
            return;
        }

        assert!(same_directory_entity(&real, &alias).unwrap());
        assert!(!same_directory_entity(&real, &other).unwrap());
        // A path that is not there is simply a different directory.
        assert!(!same_directory_entity(&real, &base.path().join("missing")).unwrap());

        // The alias works as an ancestor too: `alias/moved` lies inside `real`.
        assert_eq!(
            relate_data_dirs(&alias.join("moved"), &real).unwrap(),
            DirRelation::Inside
        );
        assert_eq!(relate_data_dirs(&alias, &real).unwrap(), DirRelation::Same);
        assert_eq!(
            relate_data_dirs(&other.join("moved"), &real).unwrap(),
            DirRelation::Unrelated
        );
    }

    /// The same folder reached as `X:\dir` and as the local admin share `\\localhost\X$\dir`
    /// spells differently after canonicalisation, so only the directory identity can tell
    /// they are one directory. Skipped where the share is not reachable.
    #[cfg(windows)]
    #[test]
    fn test_loopback_share_alias_is_the_same_directory() {
        let base = TestDataDir::new();
        let local = base.path().to_string_lossy().to_string();
        let bytes = local.as_bytes();
        if bytes.len() < 4 || bytes[1] != b':' || bytes[2] != b'\\' {
            eprintln!("SKIPPED test_loopback_share_alias_is_the_same_directory: temp dir is not on a drive letter (this run did NOT verify share aliases)");
            return;
        }
        let unc = PathBuf::from(format!(
            "\\\\localhost\\{}${}",
            char::from(bytes[0]),
            &local[2..]
        ));
        if !unc.is_dir() {
            eprintln!("SKIPPED test_loopback_share_alias_is_the_same_directory: the local admin share is not reachable (this run did NOT verify share aliases)");
            return;
        }
        fs::write(base.path().join("marker.txt"), "hello").unwrap();

        assert_ne!(
            path_compare_key(base.path()).unwrap(),
            path_compare_key(&unc).unwrap(),
            "the premise: string comparison sees two different spellings"
        );
        assert!(same_directory_entity(base.path(), &unc).unwrap());
        assert_eq!(
            relate_data_dirs(&unc, base.path()).unwrap(),
            DirRelation::Same
        );
        assert_eq!(
            relate_data_dirs(&unc.join("moved"), base.path()).unwrap(),
            DirRelation::Inside
        );
        let err = copy_dir_recursive(base.path(), &unc.join("moved")).expect_err("must refuse");
        assert!(err.contains("自身内部"), "unexpected error: {err}");
        assert!(!base.path().join("moved").exists());
    }

    #[test]
    fn test_copy_dir_recursive_refuses_to_copy_a_directory_onto_itself() {
        let src = TestDataDir::new();
        fs::write(src.path().join("marker.txt"), "hello").unwrap();

        let err = copy_dir_recursive(src.path(), src.path()).expect_err("must refuse");
        assert!(err.contains("同一个"), "unexpected error: {err}");
        assert_eq!(
            fs::read_to_string(src.path().join("marker.txt")).unwrap(),
            "hello",
            "refusal must leave the files untouched"
        );

        // The same directory reached through a link is the same directory.
        let holder = TestDataDir::new();
        let alias = holder.path().join("alias");
        if make_dir_link(&alias, src.path()) {
            let err = copy_dir_recursive(src.path(), &alias).expect_err("must refuse");
            assert!(err.contains("同一个"), "unexpected error: {err}");
            assert_eq!(
                fs::read_to_string(src.path().join("marker.txt")).unwrap(),
                "hello"
            );
        }
    }

    #[test]
    fn test_copy_worker_stops_when_the_destination_is_a_directory_being_copied() {
        let outer = TestDataDir::new();
        let inner = outer.path().join("inner");
        fs::create_dir_all(&inner).unwrap();
        fs::write(inner.join("marker.txt"), "hello").unwrap();
        let sibling = TestDataDir::new();

        // `source_chain` says `inner` is one of the directories being copied. A destination
        // that turns out to be that same directory (however it was reached) must stop the
        // copy instead of feeding on what it writes.
        let mut chain = vec![open_dir_handle(&inner).unwrap()];
        fs::write(sibling.path().join("payload.txt"), "payload").unwrap();
        let err = copy_dir_checked(sibling.path(), &inner, &mut chain).expect_err("must stop");
        assert!(err.contains("自身内部"), "unexpected error: {err}");
        assert_eq!(
            fs::read_dir(&inner).unwrap().count(),
            1,
            "the refusal comes before anything is written into the destination"
        );

        // A source directory that is already in the chain is a loop in the source tree.
        let mut chain = vec![open_dir_handle(sibling.path()).unwrap()];
        let err = copy_dir_checked(sibling.path(), &outer.path().join("out"), &mut chain)
            .expect_err("loop");
        assert!(err.contains("循环"), "unexpected error: {err}");
        assert!(!outer.path().join("out").exists());

        // An unrelated destination still copies.
        let mut chain = Vec::new();
        let target = outer.path().join("copied");
        copy_dir_checked(&inner, &target, &mut chain).unwrap();
        assert_eq!(
            fs::read_to_string(target.join("marker.txt")).unwrap(),
            "hello"
        );
        assert!(chain.is_empty(), "the chain is unwound after a copy");
    }

    #[test]
    fn test_copy_dir_recursive_refuses_destination_inside_source() {
        let src = TestDataDir::new();
        fs::write(src.path().join("marker.txt"), "hello").unwrap();
        let dst = src.path().join("moved_data");

        let err = copy_dir_recursive(src.path(), &dst).expect_err("must refuse");
        assert!(err.contains("自身内部"), "unexpected error: {err}");
        assert!(
            !dst.exists(),
            "refusal must happen before anything is created"
        );
    }

    #[test]
    fn unit_tests_never_fall_back_to_the_real_home() {
        let real_home = dirs::home_dir().expect("home");
        let data_dir = default_data_dir().expect("default data dir");
        assert_ne!(data_dir, real_home.join(DATA_DIR));
        assert_eq!(data_dir.parent(), Some(data_home_dir().unwrap().as_path()));
    }

    #[test]
    fn test_migrate_data_dir_rename_and_copy() {
        let _guard = TEST_MUTEX.lock().unwrap();

        let previous_env = std::env::var("ABV_DATA_DIR").ok();
        let previous_pointer_env = std::env::var("ABV_DATA_DIR_POINTER_FILE").ok();

        // 记录真实家目录指针，结尾断言它自始至终没被改动。
        // 背景：`migrate_data_dir` 会写数据目录指针。如果测试让它写到真实的
        // `~/.antigravity_tools_location`，那么测试一旦被中断（Ctrl-C / 超时 /
        // 进程被杀），恢复逻辑不会执行，用户的数据目录就会被永久指向 /tmp 下的
        // 临时目录 —— 应用下次启动会读到空数据目录，表现为「账号全部消失」。
        let real_pointer = dirs::home_dir()
            .expect("home")
            .join(".antigravity_tools_location");
        let real_pointer_before = fs::read_to_string(&real_pointer).ok();

        let src = TestDataDir::new();
        fs::write(src.path().join("marker.txt"), "hello").unwrap();

        let dest_parent = TestDataDir::new();
        let dest = dest_parent.path().join("moved_data");
        // 指针文件也放进临时目录（复用已存在的 dest_parent，避免多建一个目录）
        let pointer_path = dest_parent.path().join("location");

        std::env::set_var("ABV_DATA_DIR", src.path());
        std::env::set_var("ABV_DATA_DIR_POINTER_FILE", &pointer_path);

        let restore = || {
            match &previous_env {
                Some(value) => std::env::set_var("ABV_DATA_DIR", value),
                None => std::env::remove_var("ABV_DATA_DIR"),
            }
            match &previous_pointer_env {
                Some(value) => std::env::set_var("ABV_DATA_DIR_POINTER_FILE", value),
                None => std::env::remove_var("ABV_DATA_DIR_POINTER_FILE"),
            }
            if let Ok(mut guard) = data_dir_override_slot().write() {
                *guard = None;
            }
        };

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let resolved = migrate_data_dir(dest.clone()).unwrap();
            assert!(resolved.join("marker.txt").exists());
            assert!(!src.path().join("marker.txt").exists());
            assert_eq!(
                fs::read_to_string(resolved.join("marker.txt")).unwrap(),
                "hello"
            );
            let shown = format_data_dir_path(&resolved);
            assert!(
                !shown.contains(r"\\?\"),
                "migrated path must not keep Windows verbatim prefix: {shown}"
            );
            // 指针必须写在被重定向后的临时位置
            assert_eq!(
                fs::read_to_string(&pointer_path).unwrap().trim(),
                format_data_dir_path(&resolved)
            );
        }));

        let real_pointer_after = fs::read_to_string(&real_pointer).ok();
        restore();

        assert_eq!(
            real_pointer_before, real_pointer_after,
            "测试污染了真实的 ~/.antigravity_tools_location！"
        );

        if let Err(panic) = result {
            std::panic::resume_unwind(panic);
        }
    }

    #[test]
    fn test_load_account_index_with_bom_prefix() {
        let _guard = TEST_MUTEX.lock().unwrap();
        let dir = TestDataDir::new();

        // UTF-8 BOM followed by valid JSON
        let bom = [0xEF, 0xBB, 0xBF];
        let json = r#"{"version":"2.0","accounts":[],"current_account_id":null}"#;
        let mut content = Vec::new();
        content.extend_from_slice(&bom);
        content.extend_from_slice(json.as_bytes());

        write_corrupted_index(dir.path(), &content);

        let result = load_account_index_in_dir(dir.path());

        // New behavior: BOM is stripped and JSON parses successfully
        assert!(
            result.is_ok(),
            "BOM should be stripped and JSON should parse"
        );
        let index = result.unwrap();
        assert!(index.accounts.is_empty());
        println!("BOM case: successfully loaded index after sanitization");
    }

    #[test]
    fn test_load_account_index_with_nul_prefix() {
        let _guard = TEST_MUTEX.lock().unwrap();
        let dir = TestDataDir::new();

        // NUL byte prefix followed by valid JSON
        let nul = [0x00];
        let json = r#"{"version":"2.0","accounts":[],"current_account_id":null}"#;
        let mut content = Vec::new();
        content.extend_from_slice(&nul);
        content.extend_from_slice(json.as_bytes());

        write_corrupted_index(dir.path(), &content);

        let result = load_account_index_in_dir(dir.path());

        // New behavior: NUL bytes are stripped and JSON parses successfully
        assert!(
            result.is_ok(),
            "NUL prefix should be stripped and JSON should parse"
        );
        let index = result.unwrap();
        assert!(index.accounts.is_empty());
        println!("NUL prefix case: successfully loaded index after sanitization");
    }

    #[test]
    fn test_sanitize_index_content_strips_mixed_prefix() {
        let json = r#"{"version":"2.0"}"#;
        for prefix in ["\0\u{feff}\r\n\0", "\u{feff}\0\0", "\0\0", "\u{feff}", ""] {
            let content = format!("{prefix}{json}");
            assert_eq!(
                sanitize_index_content(content.as_bytes()),
                json,
                "{prefix:?}"
            );
        }
    }

    #[test]
    fn test_load_account_index_with_garbage_content() {
        let _guard = TEST_MUTEX.lock().unwrap();
        let dir = TestDataDir::new();

        // Non-JSON garbage content - should trigger recovery
        write_corrupted_index(dir.path(), b"\0\0not json");

        let result = load_account_index_in_dir(dir.path());

        // New behavior: garbage content triggers recovery, returns empty index
        assert!(
            result.is_ok(),
            "Garbage content should trigger recovery and return Ok"
        );
        let index = result.unwrap();
        assert!(
            index.accounts.is_empty(),
            "Recovered index should be empty when no account files exist"
        );
        println!("Garbage content case: successfully recovered to empty index");
    }

    #[test]
    fn test_load_account_index_with_empty_file() {
        let _guard = TEST_MUTEX.lock().unwrap();
        let dir = TestDataDir::new();

        // Empty file
        write_corrupted_index(dir.path(), b"");

        let result = load_account_index_in_dir(dir.path());

        // Current behavior: empty file returns new empty index
        assert!(result.is_ok());
        let index = result.unwrap();
        assert!(index.accounts.is_empty());
    }

    #[test]
    fn test_load_account_index_with_whitespace_only() {
        let _guard = TEST_MUTEX.lock().unwrap();
        let dir = TestDataDir::new();

        // Whitespace-only file
        write_corrupted_index(dir.path(), b"   \n\t  ");

        let result = load_account_index_in_dir(dir.path());

        // Current behavior: whitespace-only file returns new empty index
        assert!(result.is_ok());
        let index = result.unwrap();
        assert!(index.accounts.is_empty());
    }

    #[test]
    fn test_missing_index_with_existing_accounts() {
        let _guard = TEST_MUTEX.lock().unwrap();
        let dir = TestDataDir::new();

        // Create accounts directory with account files but NO accounts.json index
        create_account_file(dir.path(), "test-id-1", "user1@example.com");
        create_account_file(dir.path(), "test-id-2", "user2@example.com");

        // accounts.json does not exist
        let index_path = dir.path().join("accounts.json");
        assert!(!index_path.exists());

        // Load account index - should recover from accounts directory
        let result = load_account_index_in_dir(dir.path());
        assert!(result.is_ok(), "Should recover from accounts directory");
        let index = result.unwrap();
        assert_eq!(
            index.accounts.len(),
            2,
            "Index should have 2 accounts recovered from accounts directory"
        );

        // Verify recovered accounts have correct data
        let emails: Vec<_> = index.accounts.iter().map(|s| s.email.clone()).collect();
        assert!(emails.contains(&"user1@example.com".to_string()));
        assert!(emails.contains(&"user2@example.com".to_string()));

        // Verify account files still exist
        let accounts_dir = dir.path().join("accounts");
        let account_files: Vec<_> = fs::read_dir(&accounts_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map_or(false, |ext| ext == "json"))
            .collect();
        assert_eq!(
            account_files.len(),
            2,
            "Account files should still exist on disk"
        );

        println!("Missing index with existing accounts: recovery succeeded");
    }

    #[test]
    fn test_save_account_index_roundtrip() {
        let _guard = TEST_MUTEX.lock().unwrap();
        let dir = TestDataDir::new();

        // Build an AccountIndex with 2 accounts
        let now = chrono::Utc::now().timestamp();
        let index = AccountIndex {
            version: "2.0".to_string(),
            accounts: vec![
                AccountSummary {
                    id: "acc-1".to_string(),
                    email: "user1@example.com".to_string(),
                    name: Some("User One".to_string()),
                    disabled: false,
                    proxy_disabled: false,
                    protected_models: HashSet::new(),
                    created_at: now,
                    last_used: now,
                },
                AccountSummary {
                    id: "acc-2".to_string(),
                    email: "user2@example.com".to_string(),
                    name: None,
                    disabled: true,
                    proxy_disabled: true,
                    protected_models: HashSet::new(),
                    created_at: now - 100,
                    last_used: now - 50,
                },
            ],
            current_account_id: Some("acc-1".to_string()),
            current_target_ide: None,
            ..Default::default()
        };

        // Save the index
        save_account_index_in_dir(dir.path(), &index).expect("Failed to save account index");

        // Load it back
        let loaded = load_account_index_in_dir(dir.path()).expect("Failed to load account index");

        // Assert it matches
        assert_eq!(loaded.accounts.len(), 2, "Should have 2 accounts");
        assert_eq!(
            loaded.current_account_id,
            Some("acc-1".to_string()),
            "current_account_id should match"
        );

        // Check first account
        let acc1 = loaded
            .accounts
            .iter()
            .find(|a| a.id == "acc-1")
            .expect("acc-1 should exist");
        assert_eq!(acc1.email, "user1@example.com");
        assert_eq!(acc1.name, Some("User One".to_string()));
        assert!(!acc1.disabled);
        assert!(!acc1.proxy_disabled);

        // Check second account
        let acc2 = loaded
            .accounts
            .iter()
            .find(|a| a.id == "acc-2")
            .expect("acc-2 should exist");
        assert_eq!(acc2.email, "user2@example.com");
        assert_eq!(acc2.name, None);
        assert!(acc2.disabled);
        assert!(acc2.proxy_disabled);

        println!("save_account_index roundtrip succeeded");
    }

    #[test]
    fn test_set_current_account_id_with_target() {
        let _guard = TEST_MUTEX.lock().unwrap();
        let dir = TestDataDir::new();
        std::env::set_var("ABV_DATA_DIR", dir.path());

        // Create a dummy account index with some accounts
        let now = chrono::Utc::now().timestamp();
        let index = AccountIndex {
            version: "2.0".to_string(),
            accounts: vec![AccountSummary {
                id: "acc-1".to_string(),
                email: "user1@example.com".to_string(),
                name: Some("User One".to_string()),
                disabled: false,
                proxy_disabled: false,
                protected_models: HashSet::new(),
                created_at: now,
                last_used: now,
            }],
            current_account_id: None,
            current_target_ide: None,
            ..Default::default()
        };
        save_account_index_in_dir(dir.path(), &index).unwrap();

        // 1. Call set_current_account_id_with_target with Some("agy")
        set_current_account_id_with_target("acc-1", Some("agy")).unwrap();

        // Load back and verify
        let index = load_account_index_in_dir(dir.path()).unwrap();
        assert_eq!(index.current_account_id, Some("acc-1".to_string()));
        assert_eq!(index.current_target_ide, Some("agy".to_string()));

        // 2. Call set_current_account_id (which sets target to None)
        set_current_account_id("acc-1").unwrap();

        // Load back and verify target is None
        let index = load_account_index_in_dir(dir.path()).unwrap();
        assert_eq!(index.current_account_id, Some("acc-1".to_string()));
        assert_eq!(index.current_target_ide, None);

        // Clean up environment variable
        std::env::remove_var("ABV_DATA_DIR");
    }

    #[test]
    fn test_backup_created_on_parse_failure() {
        let _guard = TEST_MUTEX.lock().unwrap();
        let dir = TestDataDir::new();

        // Create a valid account file
        create_account_file(dir.path(), "recovered-acc", "recovered@example.com");

        // Create corrupt accounts.json with garbage (non-empty)
        let garbage_content = b"this is not valid json { broken";
        write_corrupted_index(dir.path(), garbage_content);

        // Verify accounts.json exists and is corrupt
        let index_path = dir.path().join("accounts.json");
        assert!(index_path.exists(), "accounts.json should exist");

        // Call load_account_index to trigger recovery and backup creation
        let recovered =
            load_account_index_in_dir(dir.path()).expect("Should recover from accounts");
        assert_eq!(recovered.accounts.len(), 1, "Should recover 1 account");
        assert_eq!(recovered.accounts[0].email, "recovered@example.com");
        assert_eq!(
            recovered.current_account_id,
            Some("recovered-acc".to_string())
        );

        // Assert a backup file exists with prefix "accounts.json.corrupt-"
        let data_dir = dir.path();
        let backup_files: Vec<_> = fs::read_dir(data_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.file_name()
                    .to_str()
                    .map_or(false, |name| name.starts_with("accounts.json.corrupt-"))
            })
            .collect();

        assert_eq!(backup_files.len(), 1, "Should have exactly one backup file");

        // Verify backup contains the original garbage content
        let backup_content =
            fs::read(&backup_files[0].path()).expect("Should be able to read backup file");
        assert_eq!(
            backup_content, garbage_content,
            "Backup should contain original corrupt content"
        );

        println!("Backup creation on parse failure: successfully created backup");
    }

    #[test]
    fn test_load_account_with_trailing_characters() {
        let _guard = TEST_MUTEX.lock().unwrap();
        let dir = TestDataDir::new();

        create_account_file(dir.path(), "corrupt-tail-acc", "tail@example.com");
        let account_path = dir.path().join("accounts").join("corrupt-tail-acc.json");

        // Append trailing '}' to simulate Issue #3345
        let mut raw = fs::read_to_string(&account_path).unwrap();
        raw.push('}');
        fs::write(&account_path, &raw).unwrap();

        // Load account should successfully self-heal and return valid Account
        let loaded =
            load_account_at_path(&account_path).expect("Should self-heal trailing characters");
        assert_eq!(loaded.id, "corrupt-tail-acc");
        assert_eq!(loaded.email, "tail@example.com");

        // Verify the file was cleaned and re-written as valid JSON
        let healed_raw = fs::read_to_string(&account_path).unwrap();
        let regular_parse: Result<Account, _> = serde_json::from_str(&healed_raw);
        assert!(
            regular_parse.is_ok(),
            "Healed file should be standard valid JSON"
        );
    }

    #[test]
    fn task_quota_refresh_keeps_unexpired_live_limit() {
        let _guard = TEST_MUTEX.lock().unwrap();
        let dir = TestDataDir::new();
        let account_id = "live-limit-account";
        create_account_file(dir.path(), account_id, "live-limit@example.com");
        std::env::set_var("ABV_DATA_DIR", dir.path());

        let now = chrono::Utc::now().timestamp();
        let mut account = load_account(account_id).unwrap();
        account.live_limited_models.insert(
            "gemini-3-pro-image".to_string(),
            crate::models::account::LiveLimitStatus {
                model: "gemini-3-pro-image".to_string(),
                status: 429,
                reason: "QuotaExhausted".to_string(),
                until: now + 7200,
                detected_at: now,
                message: Some(
                    r#"{"error":{"details":[{"reason":"QUOTA_EXHAUSTED","metadata":{"quotaResetDelay":"2h"}}]}}"#
                        .to_string(),
                ),
            },
        );
        account.live_limited_models.insert(
            "gemini-3.1-flash-image".to_string(),
            crate::models::account::LiveLimitStatus {
                model: "gemini-3.1-flash-image".to_string(),
                status: 429,
                reason: "QuotaExhausted".to_string(),
                until: now + 7200,
                detected_at: now,
                message: Some("QUOTA_EXHAUSTED".to_string()),
            },
        );
        account.live_limited_models.insert(
            "gemini-2.5-pro".to_string(),
            crate::models::account::LiveLimitStatus {
                model: "gemini-2.5-pro".to_string(),
                status: 429,
                reason: "QuotaExhausted".to_string(),
                until: now + 7200,
                detected_at: now,
                message: Some("QUOTA_EXHAUSTED; reset after 2h".to_string()),
            },
        );
        save_account(&account).unwrap();

        let quota: QuotaData = serde_json::from_value(serde_json::json!({
            "models": [
                {"name": "gemini-3-pro-image", "percentage": 99, "reset_time": ""},
                {"name": "gemini-3.1-flash-image", "percentage": 99, "reset_time": ""},
                {"name": "gemini-2.5-pro", "percentage": 99, "reset_time": ""}
            ],
            "last_updated": now
        }))
        .unwrap();
        update_account_quota(account_id, quota).unwrap();

        let updated = load_account(account_id).unwrap();
        assert!(updated
            .live_limited_models
            .contains_key("gemini-3-pro-image"));
        assert!(!updated
            .live_limited_models
            .contains_key("gemini-3.1-flash-image"));
        assert!(!updated.live_limited_models.contains_key("gemini-2.5-pro"));
        std::env::remove_var("ABV_DATA_DIR");
    }

    fn forbidden_test_account() -> Account {
        let mut account = Account::new(
            "forbidden-acc".to_string(),
            "forbidden@example.com".to_string(),
            TokenData::new(
                "test_access_token".to_string(),
                "test_refresh_token".to_string(),
                3600,
                None,
                None,
                None,
                false,
                None,
            ),
        );
        let mut quota = QuotaData::new();
        quota.is_forbidden = true;
        account.quota = Some(quota);
        account
    }

    #[test]
    fn healthy_probe_must_not_clear_a_concurrent_lock() {
        let before = forbidden_test_account();
        let mut current = before.clone();
        assert!(same_lock_state(&current, &before));
        current.validation_blocked = true;
        assert!(!same_lock_state(&current, &before));
        current = before.clone();
        current.manual_proxy_disabled = true;
        assert!(!same_lock_state(&current, &before));
    }

    #[test]
    fn recovery_respects_manual_and_unrelated_proxy_locks() {
        for (manual, reason, disabled) in [
            (false, Some("Forbidden (403): ÜberProxy: Error 403"), false),
            (false, None, false),
            (true, None, true),
            (true, Some("Forbidden (403): VALIDATION_REQUIRED"), true),
            (false, Some("quota_protection"), true),
            (false, Some("用户手动禁用"), true),
        ] {
            let mut account = forbidden_test_account();
            account.proxy_disabled = true;
            account.manual_proxy_disabled = manual;
            account.proxy_disabled_reason = reason.map(String::from);
            recover_after_quota_success(&mut account);
            assert_eq!(account.proxy_disabled, disabled);
            assert!(!account.quota.unwrap().is_forbidden);
        }
    }

    #[test]
    fn task_batch_refresh_skips_forbidden_account_while_validation_block_active() {
        let now = 1_000_000;
        let mut account = forbidden_test_account();
        account.validation_blocked = true;
        account.validation_blocked_until = Some(now + 600);
        assert!(should_skip_forbidden_in_batch_refresh(&account, now));
    }

    #[test]
    fn task_batch_refresh_reprobes_forbidden_account_after_validation_block_expired() {
        let now = 1_000_000;
        let mut account = forbidden_test_account();
        account.validation_blocked = true;
        account.validation_blocked_until = Some(now - 1);
        assert!(!should_skip_forbidden_in_batch_refresh(&account, now));

        // A block without a recorded deadline cannot stay active forever.
        account.validation_blocked_until = None;
        assert!(!should_skip_forbidden_in_batch_refresh(&account, now));

        // Disabled and proxy-disabled accounts are only re-probed, never re-enabled here.
        account.proxy_disabled = true;
        account.proxy_disabled_reason = Some("Forbidden (403): VALIDATION_REQUIRED".to_string());
        assert!(!should_skip_forbidden_in_batch_refresh(&account, now));
        assert!(account.proxy_disabled);
    }

    #[test]
    fn task_batch_refresh_reprobes_plain_forbidden_account() {
        let now = 1_000_000;
        let mut account = forbidden_test_account();
        assert!(!should_skip_forbidden_in_batch_refresh(&account, now));

        account.proxy_disabled = true;
        account.disabled = true;
        assert!(!should_skip_forbidden_in_batch_refresh(&account, now));
    }

    #[test]
    fn task_batch_refresh_never_skips_non_forbidden_account() {
        let now = 1_000_000;
        let mut account = forbidden_test_account();
        account.quota = Some(QuotaData::new());
        assert!(!should_skip_forbidden_in_batch_refresh(&account, now));

        account.validation_blocked = true;
        account.validation_blocked_until = Some(now + 600);
        assert!(!should_skip_forbidden_in_batch_refresh(&account, now));

        account.quota = None;
        assert!(!should_skip_forbidden_in_batch_refresh(&account, now));
    }

    fn create_probe_test_account(account_id: &str) -> Account {
        let now = chrono::Utc::now().timestamp();
        let mut account = Account::new(
            account_id.to_string(),
            format!("{}@example.com", account_id),
            TokenData::new(
                "test_access_token".to_string(),
                "test_refresh_token".to_string(),
                3600,
                Some(format!("{}@example.com", account_id)),
                Some("test-project".to_string()),
                None,
                false,
                None,
            ),
        );
        account.name = Some("Probe Test".to_string());
        account.token.expiry_timestamp = now + 3600;
        save_account(&account).unwrap();
        let mut index = AccountIndex::new();
        index.accounts.push(AccountSummary {
            id: account.id.clone(),
            email: account.email.clone(),
            name: account.name.clone(),
            disabled: false,
            proxy_disabled: false,
            protected_models: HashSet::new(),
            created_at: account.created_at,
            last_used: account.last_used,
        });
        save_account_index(&index).unwrap();
        account
    }

    fn healthy_test_quota() -> QuotaData {
        let mut quota = QuotaData::new();
        quota.models.push(crate::models::quota::ModelQuota {
            name: "gemini-3.5-flash-lite".to_string(),
            percentage: 100,
            reset_time: String::new(),
            display_name: None,
            supports_images: None,
            supports_thinking: None,
            thinking_budget: None,
            recommended: None,
            max_tokens: None,
            max_output_tokens: None,
            supported_mime_types: None,
        });
        quota
    }

    #[tokio::test]
    async fn test_forced_refresh_validation_probe_beats_quota_200_and_persists_lock() {
        let _guard = SHARED_TEST_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let dir = TestDataDir::new();
        std::env::set_var("ABV_DATA_DIR", dir.path());
        let mut account = create_probe_test_account("probe-validation");
        let reason = r#"{"error":{"code":403,"message":"VALIDATION_REQUIRED","details":[{"metadata":{"validation_url":"https://accounts.google.com/challenge"}}]}}"#;
        let quota_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let quota_calls_clone = quota_calls.clone();

        let quota = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            fetch_quota_with_retry_ext_with(
                &mut account,
                true,
                |_, _, _, _| {
                    Box::pin(async {
                        crate::modules::quota::BanProbeOutcome::ValidationRequired(
                            reason.to_string(),
                        )
                    })
                },
                move |_, _, _, _| {
                    quota_calls_clone.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Box::pin(async { Ok((healthy_test_quota(), Some("test-project".to_string()))) })
                },
            ),
        )
        .await
        .expect("refresh must not deadlock")
        .unwrap();

        assert!(quota.is_forbidden);
        assert_eq!(quota_calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        update_account_quota(&account.id, quota).unwrap();
        let saved = load_account(&account.id).unwrap();
        assert!(saved.validation_blocked);
        assert!(saved.proxy_disabled);
        assert_eq!(
            saved.proxy_disabled_reason.as_deref(),
            Some("validation_required")
        );
        assert_eq!(
            saved.validation_url.as_deref(),
            Some("https://accounts.google.com/challenge")
        );
        assert_eq!(
            saved.probe_state,
            Some(crate::models::AccountProbeState::ValidationRequired)
        );
        assert_eq!(
            saved.validation_blocked_until,
            saved
                .last_ban_probed_at
                .map(|observed_at| observed_at + 600)
        );
        assert!(saved.last_ban_probed_at.is_some());
        assert!(saved.quota.as_ref().unwrap().is_forbidden);
        std::env::remove_var("ABV_DATA_DIR");
    }

    #[tokio::test]
    async fn test_unknown_probe_preserves_validation_lock_and_cooldown_does_not_recover() {
        let _guard = SHARED_TEST_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let dir = TestDataDir::new();
        std::env::set_var("ABV_DATA_DIR", dir.path());
        let mut account = create_probe_test_account("probe-unknown");
        let challenge_at = chrono::Utc::now().timestamp() - 601;
        let starting_lock_revision = account.system_lock_revision;
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            commit_probe_outcome(
                &mut account,
                crate::modules::quota::BanProbeOutcome::ValidationRequired(
                    "VALIDATION_REQUIRED".to_string(),
                ),
                challenge_at,
                starting_lock_revision,
            ),
        )
        .await
        .expect("validation probe commit must not deadlock")
        .unwrap();

        let quota = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            fetch_quota_with_retry_ext_with(
                &mut account,
                true,
                |_, _, _, _| Box::pin(async { crate::modules::quota::BanProbeOutcome::Unknown }),
                |_, _, _, _| {
                    Box::pin(async { Ok((healthy_test_quota(), Some("test-project".to_string()))) })
                },
            ),
        )
        .await
        .expect("refresh must not deadlock")
        .unwrap();

        assert!(quota.is_forbidden);
        update_account_quota(&account.id, quota).unwrap();
        let saved = load_account(&account.id).unwrap();
        assert!(saved.validation_blocked);
        assert!(saved.is_validation_reprobe_due(chrono::Utc::now().timestamp()));
        assert_eq!(
            saved.probe_state,
            Some(crate::models::AccountProbeState::Unknown)
        );
        std::env::remove_var("ABV_DATA_DIR");
        assert_eq!(saved.validation_blocked_until, Some(challenge_at + 600));
        assert_eq!(saved.last_ban_probed_at, Some(challenge_at));
    }

    #[tokio::test]
    async fn test_unknown_probe_preserves_conclusive_cooldown_across_quota_write() {
        let _guard = SHARED_TEST_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let dir = TestDataDir::new();
        std::env::set_var("ABV_DATA_DIR", dir.path());
        let mut account = create_probe_test_account("probe-cooldown");
        let previous_probe = chrono::Utc::now().timestamp() - 21601;
        account.merge_probe_observation(previous_probe, crate::models::AccountProbeState::Healthy);
        save_account(&account).unwrap();

        let quota = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            fetch_quota_with_retry_ext_with(
                &mut account,
                true,
                |_, _, _, _| Box::pin(async { crate::modules::quota::BanProbeOutcome::Unknown }),
                |_, _, _, _| Box::pin(async { Ok((healthy_test_quota(), None)) }),
            ),
        )
        .await
        .expect("refresh must not deadlock")
        .unwrap();
        assert!(!quota.is_forbidden);
        update_account_quota(&account.id, quota).unwrap();
        let saved = load_account(&account.id).unwrap();
        std::env::remove_var("ABV_DATA_DIR");

        assert_eq!(saved.last_ban_probed_at, Some(previous_probe));
        assert_eq!(
            saved.probe_state,
            Some(crate::models::AccountProbeState::Unknown)
        );
    }

    #[tokio::test]
    async fn test_validation_recovery_requires_authoritative_healthy_probe() {
        let _guard = SHARED_TEST_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let dir = TestDataDir::new();
        std::env::set_var("ABV_DATA_DIR", dir.path());
        let account = create_probe_test_account("probe-recovery");
        mark_account_validation_blocked(
            &account.id,
            chrono::Utc::now().timestamp() - 1,
            "VALIDATION_REQUIRED",
        )
        .unwrap();

        let recovered = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            probe_validation_recovery_with(&account.id, chrono::Utc::now().timestamp(), |_, _| {
                Box::pin(async { crate::modules::quota::BanProbeOutcome::Healthy })
            }),
        )
        .await
        .expect("recovery must not deadlock")
        .unwrap();
        assert!(recovered);
        let saved = load_account(&account.id).unwrap();
        assert!(!saved.validation_blocked);
        assert!(!saved.proxy_disabled);
        assert_eq!(
            saved.probe_state,
            Some(crate::models::AccountProbeState::Healthy)
        );
        std::env::remove_var("ABV_DATA_DIR");
    }

    #[tokio::test]
    async fn test_concurrent_validation_lock_beats_older_successful_probe() {
        let _guard = SHARED_TEST_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let dir = TestDataDir::new();
        std::env::set_var("ABV_DATA_DIR", dir.path());
        let mut account = create_probe_test_account("probe-race");
        let account_id = account.id.clone();

        let quota = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            fetch_quota_with_retry_ext_with(
                &mut account,
                true,
                move |_, _, _, _| {
                    let account_id = account_id.clone();
                    Box::pin(async move {
                        mark_account_validation_blocked(
                            &account_id,
                            chrono::Utc::now().timestamp() + 600,
                            "VALIDATION_REQUIRED: concurrent request",
                        )
                        .unwrap();
                        crate::modules::quota::BanProbeOutcome::Healthy
                    })
                },
                |_, _, _, _| {
                    Box::pin(async { Ok((healthy_test_quota(), Some("test-project".to_string()))) })
                },
            ),
        )
        .await
        .expect("refresh must not deadlock")
        .unwrap();

        assert!(quota.is_forbidden);
        update_account_quota(&account.id, quota).unwrap();
        let saved = load_account(&account.id).unwrap();
        assert!(
            saved.validation_blocked,
            "older Healthy probe must not clear a concurrent lock"
        );
        std::env::remove_var("ABV_DATA_DIR");
    }

    #[tokio::test]
    async fn test_stale_healthy_result_cannot_overwrite_same_second_validation_probe() {
        let _guard = SHARED_TEST_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let dir = TestDataDir::new();
        std::env::set_var("ABV_DATA_DIR", dir.path());
        let mut account = create_probe_test_account("probe-same-second");
        let observed_at = chrono::Utc::now().timestamp();

        let starting_lock_revision = account.system_lock_revision;
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            commit_probe_outcome(
                &mut account,
                crate::modules::quota::BanProbeOutcome::ValidationRequired(
                    "VALIDATION_REQUIRED: newer".to_string(),
                ),
                observed_at,
                starting_lock_revision,
            ),
        )
        .await
        .expect("validation probe commit must not deadlock")
        .unwrap();

        let starting_lock_revision = account.system_lock_revision;
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            commit_probe_outcome(
                &mut account,
                crate::modules::quota::BanProbeOutcome::Unknown,
                observed_at + 1,
                starting_lock_revision,
            ),
        )
        .await
        .expect("unknown probe commit must not deadlock")
        .unwrap();
        assert_eq!(
            account.probe_state,
            Some(crate::models::AccountProbeState::Unknown)
        );

        let starting_lock_revision = account.system_lock_revision;
        let stale = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            commit_probe_outcome(
                &mut account,
                crate::modules::quota::BanProbeOutcome::Healthy,
                observed_at,
                starting_lock_revision,
            ),
        )
        .await
        .expect("stale probe commit must not deadlock")
        .unwrap();

        assert!(stale.blocked_quota.is_some());
        let saved = load_account(&account.id).unwrap();
        assert!(saved.validation_blocked);
        assert_eq!(
            saved.probe_state,
            Some(crate::models::AccountProbeState::Unknown)
        );
        std::env::remove_var("ABV_DATA_DIR");
    }

    #[tokio::test]
    async fn test_misflagged_uberproxy_403_free_account_unlocks_on_healthy_batch_probe() {
        let _guard = SHARED_TEST_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let dir = TestDataDir::new();
        std::env::set_var("ABV_DATA_DIR", dir.path());

        let mut account = create_probe_test_account("free-uberproxy-403");
        account.proxy_disabled = true;
        account.manual_proxy_disabled = false;
        account.proxy_disabled_reason = Some(
            "Forbidden (403): <!DOCTYPE html><html><head><title>ÜberProxy: Error 403</title></head><body>Sandbox Service Lockdown</body></html>"
                .to_string(),
        );
        let mut locked_q = QuotaData::new();
        locked_q.is_forbidden = true;
        locked_q.forbidden_reason = Some(
            "<!DOCTYPE html><html><head><title>ÜberProxy: Error 403</title></head></html>"
                .to_string(),
        );
        account.quota = Some(locked_q);
        save_account(&account).unwrap();
        let mut index = load_account_index().unwrap();
        index.accounts[0].proxy_disabled = true;
        save_account_index(&index).unwrap();

        // Batch refresh uses force_probe = false
        let quota = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            fetch_quota_with_retry_ext_with(
                &mut account,
                false,
                |_, _, _, _| Box::pin(async { crate::modules::quota::BanProbeOutcome::Healthy }),
                |_, _, _, _| {
                    Box::pin(async { Ok((healthy_test_quota(), Some("aicode-consumers".into()))) })
                },
            ),
        )
        .await
        .expect("batch refresh probe must not deadlock")
        .unwrap();

        assert!(!quota.is_forbidden);
        update_account_quota(&account.id, quota).unwrap();
        let saved = load_account(&account.id).unwrap();
        let saved_index = load_account_index().unwrap();
        std::env::remove_var("ABV_DATA_DIR");

        assert!(!saved.proxy_disabled);
        assert!(saved.proxy_disabled_reason.is_none());
        assert!(!saved.quota.as_ref().unwrap().is_forbidden);
        assert!(saved.quota.as_ref().unwrap().forbidden_reason.is_none());
        assert_eq!(
            saved.probe_state,
            Some(crate::models::AccountProbeState::Healthy)
        );
        assert!(saved.last_ban_probed_at.is_some());
        assert!(!saved_index.accounts[0].proxy_disabled);
    }

    #[test]
    fn test_clear_account_ban_preserves_manual_proxy_disabled() {
        let _guard = SHARED_TEST_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let dir = TestDataDir::new();
        std::env::set_var("ABV_DATA_DIR", dir.path());

        let account = create_probe_test_account("test-manual-preserve-acc");
        let acc_id = account.id.as_str();

        toggle_proxy_status(acc_id, false, Some("testing manual off")).unwrap();
        let manual_off = load_account(acc_id).unwrap();
        assert!(manual_off.manual_proxy_disabled);
        assert!(manual_off.proxy_disabled);

        let ban_info = AccountBanInfo {
            code: "TOS_VIOLATION".to_string(),
            message: "Terms of Service violation".to_string(),
            appeal_url: None,
        };
        mark_account_banned(acc_id, &ban_info).unwrap();
        let banned_acc = load_account(acc_id).unwrap();
        assert!(banned_acc.banned);

        clear_account_ban(acc_id).unwrap();
        let unbanned_acc = load_account(acc_id).unwrap();
        std::env::remove_var("ABV_DATA_DIR");

        assert!(!unbanned_acc.banned);
        assert!(
            unbanned_acc.manual_proxy_disabled,
            "manual_proxy_disabled intent must be preserved"
        );
        assert!(
            unbanned_acc.proxy_disabled,
            "unbanning must not re-enable a manually disabled account"
        );
    }
}

/// Global account write lock to prevent corruption during concurrent operations
static ACCOUNT_INDEX_LOCK: Lazy<Mutex<()>> = Lazy::new(|| Mutex::new(()));

pub(crate) fn lock_account_file_updates() -> Result<std::sync::MutexGuard<'static, ()>, String> {
    ACCOUNT_INDEX_LOCK
        .lock()
        .map_err(|e| format!("failed_to_acquire_lock: {}", e))
}

// ... existing constants ...
const DATA_DIR: &str = ".antigravity_tools";
const LOCATION_POINTER_FILE: &str = ".antigravity_tools_location";
const ACCOUNTS_INDEX: &str = "accounts.json";
const ACCOUNTS_DIR: &str = "accounts";
const DATA_DIR_POINTER_FILE: &str = "data_dir.txt";

/// 获取数据目录自举指针文件路径（保存在系统标准配置目录下）
pub fn get_data_dir_pointer_file() -> Option<PathBuf> {
    dirs::config_dir().map(|p| p.join("antigravity-tools").join(DATA_DIR_POINTER_FILE))
}

static DATA_DIR_OVERRIDE: OnceLock<RwLock<Option<PathBuf>>> = OnceLock::new();

fn data_dir_override_slot() -> &'static RwLock<Option<PathBuf>> {
    DATA_DIR_OVERRIDE.get_or_init(|| RwLock::new(None))
}

/// 数据目录指针文件的路径。
///
/// 可用 `ABV_DATA_DIR_POINTER_FILE` 覆盖（测试 / Docker 用）。
///
/// 为什么必须支持覆盖：单元测试会调用 `migrate_data_dir`，它经由 `apply_data_dir`
/// 写入这个指针。若指针固定指向真实的 `~/.antigravity_tools_location`，那么测试一旦
/// 被中断（Ctrl-C、超时、崩溃、进程被杀），恢复逻辑就不会执行，指针会被永久留在
/// 临时目录上 —— 应用下次启动就会读到一个空的数据目录，表现为「账号全部消失」。
fn location_pointer_path() -> Result<PathBuf, String> {
    if let Ok(custom) = std::env::var("ABV_DATA_DIR_POINTER_FILE") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return Ok(normalize_data_dir_path(trimmed));
        }
    }
    Ok(data_home_dir()?.join(LOCATION_POINTER_FILE))
}

/// Home folder that holds the default data dir and the location pointer.
#[cfg(not(test))]
fn data_home_dir() -> Result<PathBuf, String> {
    dirs::home_dir().ok_or_else(|| "failed_to_get_home_dir".to_string())
}

/// Unit tests get a throwaway home. Many tests end with `remove_var("ABV_DATA_DIR")`, so every
/// later test that opens a database used to land in the developer's real `~/.antigravity_tools`
/// and wrote test tokens there and emptied the IP blacklist and whitelist.
#[cfg(test)]
fn data_home_dir() -> Result<PathBuf, String> {
    static TEST_HOME: OnceLock<PathBuf> = OnceLock::new();
    let home = TEST_HOME.get_or_init(|| {
        std::env::temp_dir().join(format!(
            "antigravity-tools-test-home-{}",
            uuid::Uuid::new_v4()
        ))
    });
    ensure_dir(home)?;
    Ok(home.clone())
}

fn default_data_dir() -> Result<PathBuf, String> {
    Ok(data_home_dir()?.join(DATA_DIR))
}

fn ensure_dir(path: &Path) -> Result<(), String> {
    if !path.exists() {
        fs::create_dir_all(path).map_err(|e| format!("failed_to_create_data_dir: {}", e))?;
    }
    Ok(())
}

/// Strip Windows `\\?\` / `\\?\UNC\` prefixes and quotes so paths stay portable
/// across Windows, Linux, macOS and Docker (`ABV_DATA_DIR=/app/data`).
fn strip_extended_path_prefix(input: &str) -> String {
    let s = input
        .trim()
        .trim_matches(|c| c == '"' || c == '\'' || c == '\u{feff}');
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{}", rest);
    }
    if let Some(rest) = s.strip_prefix(r"\\?\") {
        return rest.to_string();
    }
    if let Some(rest) = s.strip_prefix("//?/UNC/") {
        return format!("//{}", rest);
    }
    if let Some(rest) = s.strip_prefix("//?/") {
        return rest.to_string();
    }
    s.to_string()
}

fn expand_user_path(input: &str) -> Option<PathBuf> {
    if input == "~" || input.starts_with("~/") || input.starts_with("~\\") {
        let home = dirs::home_dir()?;
        let rest = input
            .trim_start_matches('~')
            .trim_start_matches(['/', '\\']);
        return Some(if rest.is_empty() {
            home
        } else {
            home.join(rest)
        });
    }
    None
}

/// Normalize a data-dir path for persistence, env vars and UI display.
pub fn normalize_data_dir_path(path: impl AsRef<Path>) -> PathBuf {
    let raw = path.as_ref().to_string_lossy();
    let stripped = strip_extended_path_prefix(&raw);
    if let Some(expanded) = expand_user_path(&stripped) {
        return expanded;
    }
    PathBuf::from(stripped)
}

/// Human-readable path without Windows verbatim prefixes.
pub fn format_data_dir_path(path: &Path) -> String {
    normalize_data_dir_path(path).to_string_lossy().into_owned()
}

/// Drop `.` and resolve `..` textually (no filesystem access).
fn lexically_clean(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                let can_pop = matches!(out.components().next_back(), Some(Component::Normal(_)));
                if can_pop {
                    out.pop();
                } else {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// `true` only for "this path (or a part of it) is not there": the one error for which it is
/// correct to keep looking for an existing ancestor. Anything else (access denied, invalid
/// name, I/O failure) says nothing about whether the path exists, so it must not be read as
/// "does not exist".
fn is_missing_path_error(err: &std::io::Error) -> bool {
    matches!(
        err.kind(),
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
    )
}

/// Canonical form of `path`, also for paths that do not exist yet.
///
/// A path that does not exist cannot be canonicalized as a whole, so it used to be returned
/// verbatim. That made "is the destination inside the source?" compare a canonical source
/// (symlinks / Windows 8.3 short names such as `RUNNER~1` resolved) against an unresolved
/// destination, miss the nesting, and let `copy_dir_recursive` copy a directory into itself
/// until the stack overflowed. Here the deepest existing ancestor is canonicalized and the
/// missing tail is appended, so both sides use the same spelling.
///
/// Only a NotFound-type error means "missing"; every other `canonicalize` error (for example
/// access denied on an SMB ancestor) is returned, because falling back to a textual guess
/// there is exactly how an aliased destination slips past the nesting check.
fn resolve_existing_path(path: &Path) -> Result<PathBuf, String> {
    let normalized = normalize_data_dir_path(path);
    match normalized.canonicalize() {
        Ok(canon) => return Ok(normalize_data_dir_path(canon)),
        Err(e) if is_missing_path_error(&e) => {}
        Err(e) => {
            return Err(format!(
                "无法解析数据目录路径 {}: {}",
                normalized.display(),
                e
            ))
        }
    }

    let cleaned = lexically_clean(&normalized);
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    let mut current: &Path = cleaned.as_path();
    loop {
        match current.canonicalize() {
            Ok(canon) => {
                let mut resolved = normalize_data_dir_path(canon);
                for part in tail.iter().rev() {
                    resolved.push(part);
                }
                return Ok(resolved);
            }
            Err(e) if is_missing_path_error(&e) => {}
            Err(e) => return Err(format!("无法解析数据目录路径 {}: {}", current.display(), e)),
        }
        match (current.parent(), current.file_name()) {
            (Some(parent), Some(name)) if !parent.as_os_str().is_empty() => {
                tail.push(name.to_os_string());
                current = parent;
            }
            _ => return Ok(cleaned),
        }
    }
}

fn path_compare_key(path: &Path) -> Result<String, String> {
    let mut s = resolve_existing_path(path)?
        .to_string_lossy()
        .replace('\\', "/");
    while s.len() > 1 && s.ends_with('/') {
        s.pop();
    }
    #[cfg(windows)]
    {
        s = s.to_ascii_lowercase();
    }
    Ok(s)
}

/// How one directory relates to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DirRelation {
    Unrelated,
    /// Same directory (possibly spelled differently).
    Same,
    /// `inner` lies strictly below `outer`.
    Inside,
}

/// Open a directory only to learn its identity. On Windows the handle asks for
/// FILE_READ_ATTRIBUTES (not GENERIC_READ), so an ancestor that may be traversed but not
/// listed can still be identified; `same_file::Handle::from_path` would be refused there.
fn open_dir_handle(path: &Path) -> std::io::Result<same_file::Handle> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let file = fs::OpenOptions::new()
            .access_mode(0x80) // FILE_READ_ATTRIBUTES
            .custom_flags(0x0200_0000) // FILE_FLAG_BACKUP_SEMANTICS (open directories)
            .open(path)?;
        same_file::Handle::from_file(file)
    }
    #[cfg(not(windows))]
    {
        same_file::Handle::from_path(path)
    }
}

/// Whether `a` and `b` are the same directory on disk (volume + file id on Windows,
/// device + inode elsewhere). A path that is not there is a different directory from any
/// existing one (`Ok(false)`); any other failure to open either side is an error, never a
/// guess, because "cannot tell" must stop a move that ends in deleting the source.
fn same_directory_entity(a: &Path, b: &Path) -> Result<bool, String> {
    let open = |p: &Path| match open_dir_handle(p) {
        Ok(handle) => Ok(Some(handle)),
        Err(e) if is_missing_path_error(&e) => Ok(None),
        Err(e) => Err(format!("无法确认目录身份 {}: {}", p.display(), e)),
    };
    match (open(a)?, open(b)?) {
        (Some(a), Some(b)) => Ok(a == b),
        _ => Ok(false),
    }
}

/// Relation of `inner` to `outer`. Beyond comparing canonical spellings, the existing
/// ancestors of `inner` are compared with `outer` by directory identity, so the same folder
/// reached through another namespace (for example a drive path and a local SMB share) is
/// still recognised.
fn relate_data_dirs(inner: &Path, outer: &Path) -> Result<DirRelation, String> {
    let inner_key = path_compare_key(inner)?;
    let outer_key = path_compare_key(outer)?;
    if inner_key == outer_key {
        return Ok(DirRelation::Same);
    }
    if inner_key.starts_with(&(outer_key + "/")) {
        return Ok(DirRelation::Inside);
    }

    let resolved_inner = resolve_existing_path(inner)?;
    let resolved_outer = resolve_existing_path(outer)?;
    for (depth, ancestor) in resolved_inner.ancestors().enumerate() {
        if same_directory_entity(ancestor, &resolved_outer)? {
            return Ok(if depth == 0 {
                DirRelation::Same
            } else {
                DirRelation::Inside
            });
        }
    }
    Ok(DirRelation::Unrelated)
}

fn paths_equivalent(a: &Path, b: &Path) -> Result<bool, String> {
    Ok(relate_data_dirs(a, b)? == DirRelation::Same)
}

fn is_nested_data_dir(inner: &Path, outer: &Path) -> Result<bool, String> {
    Ok(relate_data_dirs(inner, outer)? == DirRelation::Inside)
}

fn persist_clean_env(dir: &Path) {
    std::env::set_var("ABV_DATA_DIR", format_data_dir_path(dir));
}

fn read_location_pointer() -> Option<PathBuf> {
    let path = location_pointer_path().ok()?;
    let content = fs::read_to_string(path).ok()?;
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return None;
    }
    let cleaned = normalize_data_dir_path(trimmed);
    if format_data_dir_path(&cleaned) != trimmed {
        let _ = write_location_pointer(&cleaned);
    }
    Some(cleaned)
}

fn write_location_pointer(dir: &Path) -> Result<(), String> {
    let pointer = location_pointer_path()?;
    fs::write(&pointer, format_data_dir_path(dir).as_bytes())
        .map_err(|e| format!("写入数据目录指针失败: {}", e))
}

fn is_default_data_dir(dir: &Path) -> bool {
    // Only decides whether a location pointer file is written, so "cannot tell" safely
    // counts as "not the default" (the pointer is then written, never silently dropped).
    default_data_dir()
        .map(|d| paths_equivalent(&d, dir).unwrap_or(false) || d == dir)
        .unwrap_or(false)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    // Copying a directory into its own subtree never terminates: every level re-lists the
    // freshly created destination. Refuse before touching the disk. Copying a directory onto
    // itself would overwrite every file with itself, so that is refused too.
    match relate_data_dirs(dst, src)? {
        DirRelation::Unrelated => {}
        DirRelation::Inside => return Err("不能把数据目录复制到自身内部".to_string()),
        DirRelation::Same => return Err("来源与目标是同一个数据目录".to_string()),
    }
    let mut source_chain = Vec::new();
    copy_dir_checked(src, dst, &mut source_chain)
}

/// Recursive worker of [`copy_dir_recursive`]. `source_chain` holds the identity of every
/// source directory currently being copied (outermost first). The destination directory
/// must never be one of them, and a source subdirectory must never be one of its own
/// ancestors: either way the copy would feed on what it is writing and never end. Checked on
/// the real directories, so aliases and links that string comparison cannot see are caught.
fn copy_dir_checked(
    src: &Path,
    dst: &Path,
    source_chain: &mut Vec<same_file::Handle>,
) -> Result<(), String> {
    let src_id = open_dir_handle(src)
        .map_err(|e| format!("无法确认来源数据目录身份 {}: {}", src.display(), e))?;
    if source_chain.contains(&src_id) {
        return Err("来源数据目录存在循环，已停止复制".to_string());
    }
    // Decide on the destination's identity before creating anything: a destination that
    // already exists and is a source directory must stop the copy without a single write.
    let overlaps = |dst_id: &same_file::Handle| dst_id == &src_id || source_chain.contains(dst_id);
    let existed = match open_dir_handle(dst) {
        Ok(dst_id) => {
            if overlaps(&dst_id) {
                return Err("不能把数据目录复制到自身内部".to_string());
            }
            true
        }
        Err(e) if is_missing_path_error(&e) => false,
        Err(e) => return Err(format!("无法确认目标数据目录身份 {}: {}", dst.display(), e)),
    };
    fs::create_dir_all(dst).map_err(|e| format!("创建目标数据目录失败: {}", e))?;
    if !existed {
        // Just created: it cannot be an old source directory, but if a link on the way made
        // it one, say so instead of copying into it.
        let dst_id = open_dir_handle(dst)
            .map_err(|e| format!("无法确认目标数据目录身份 {}: {}", dst.display(), e))?;
        if overlaps(&dst_id) {
            return Err("不能把数据目录复制到自身内部".to_string());
        }
    }
    source_chain.push(src_id);
    for entry in fs::read_dir(src).map_err(|e| format!("读取原数据目录失败: {}", e))? {
        let entry = entry.map_err(|e| format!("读取数据目录项失败: {}", e))?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        let file_type = entry
            .file_type()
            .map_err(|e| format!("读取数据目录项类型失败: {}", e))?;
        if file_type.is_dir() {
            copy_dir_checked(&from, &to, source_chain)?;
        } else {
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("创建目标子目录失败: {}", e))?;
            }
            fs::copy(&from, &to).map_err(|e| format!("复制文件失败 {}: {}", from.display(), e))?;
        }
    }
    source_chain.pop();
    Ok(())
}

fn dir_is_empty(path: &Path) -> Result<bool, String> {
    let mut entries = fs::read_dir(path).map_err(|e| format!("读取目标目录失败: {}", e))?;
    Ok(entries.next().is_none())
}

fn apply_data_dir(dir: &Path) -> Result<(), String> {
    let dir = normalize_data_dir_path(dir);
    ensure_dir(&dir)?;
    if is_default_data_dir(&dir) {
        if let Ok(pointer) = location_pointer_path() {
            let _ = fs::remove_file(pointer);
        }
    } else {
        write_location_pointer(&dir)?;
    }
    if let Ok(mut guard) = data_dir_override_slot().write() {
        *guard = Some(dir.clone());
    }
    persist_clean_env(&dir);
    Ok(())
}

/// Get data directory path
pub fn get_data_dir() -> Result<PathBuf, String> {
    // 1. Process env (tests, Docker, and in-process override after migrate)
    if let Ok(env_path) = std::env::var("ABV_DATA_DIR") {
        if !env_path.trim().is_empty() {
            let data_dir = normalize_data_dir_path(&env_path);
            ensure_dir(&data_dir)?;
            if format_data_dir_path(&data_dir) != env_path {
                persist_clean_env(&data_dir);
            }
            return Ok(data_dir);
        }
    }

    // 2. Runtime override (pointer already loaded this session)
    if let Ok(guard) = data_dir_override_slot().read() {
        if let Some(ref path) = *guard {
            let data_dir = normalize_data_dir_path(path);
            ensure_dir(&data_dir)?;
            return Ok(data_dir);
        }
    }

    // 3. Pointer file outside the data dir so deleting the old folder still finds the new path
    if let Some(path) = read_location_pointer() {
        ensure_dir(&path)?;
        if let Ok(mut guard) = data_dir_override_slot().write() {
            *guard = Some(path.clone());
        }
        return Ok(path);
    }

    // 4. Default ~/.antigravity_tools
    let data_dir = default_data_dir()?;
    ensure_dir(&data_dir)?;
    Ok(data_dir)
}

/// Move the data directory to `new_dir`, persist the location, and switch all runtime lookups.
pub fn migrate_data_dir(new_dir: PathBuf) -> Result<PathBuf, String> {
    let new_dir = normalize_data_dir_path(new_dir);
    let new_dir = if new_dir.as_os_str().is_empty() {
        return Err("目标数据目录不能为空".to_string());
    } else if new_dir.is_absolute() {
        new_dir
    } else {
        std::env::current_dir()
            .map_err(|e| format!("无法解析相对路径: {}", e))?
            .join(new_dir)
    };

    let old_dir = normalize_data_dir_path(get_data_dir()?);
    // Every check below can fail to give an answer (access denied on an ancestor, an
    // unreadable alias). That is an error, not "no overlap": nothing has been moved yet, and
    // a wrong "no overlap" ends in copying a tree into itself or deleting the source.
    match relate_data_dirs(&new_dir, &old_dir)? {
        DirRelation::Same => {
            apply_data_dir(&old_dir)?;
            return resolve_existing_path(&old_dir);
        }
        DirRelation::Inside => return Err("不能把数据目录迁移到自身内部".to_string()),
        DirRelation::Unrelated => {}
    }

    if new_dir.exists() {
        if new_dir.is_file() {
            return Err("目标路径已存在且不是目录".to_string());
        }
        if !dir_is_empty(&new_dir)? {
            return Err("目标目录不是空文件夹，请选择空目录或新路径".to_string());
        }
        copy_dir_recursive(&old_dir, &new_dir)?;
        let _ = fs::remove_dir_all(&old_dir);
    } else if let Some(parent) = new_dir.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建目标父目录失败: {}", e))?;
        match fs::rename(&old_dir, &new_dir) {
            Ok(()) => {}
            Err(_) => {
                copy_dir_recursive(&old_dir, &new_dir)?;
                let _ = fs::remove_dir_all(&old_dir);
            }
        }
    } else {
        return Err("目标路径无效".to_string());
    }

    // The data is already in place here; the canonical spelling is only used for the
    // persisted pointer, so a failure to canonicalize falls back to the path we just filled.
    let resolved = resolve_existing_path(&new_dir).unwrap_or(new_dir);
    apply_data_dir(&resolved)?;
    Ok(resolved)
}

/// Get accounts directory path
pub fn get_accounts_dir() -> Result<PathBuf, String> {
    let data_dir = get_data_dir()?;
    let accounts_dir = data_dir.join(ACCOUNTS_DIR);

    if !accounts_dir.exists() {
        fs::create_dir_all(&accounts_dir)
            .map_err(|e| format!("failed_to_create_accounts_dir: {}", e))?;
    }

    Ok(accounts_dir)
}

/// Load account index from a specific directory (internal helper)
fn load_account_index_in_dir(data_dir: &PathBuf) -> Result<AccountIndex, String> {
    let index_path = data_dir.join(ACCOUNTS_INDEX);

    if !index_path.exists() {
        crate::modules::logger::log_warn(
            "Account index file not found, attempting recovery from accounts directory",
        );
        let recovered = rebuild_index_from_accounts_in_dir(data_dir)?;
        try_save_recovered_index(data_dir, &index_path, &recovered, None)?;
        return Ok(recovered);
    }

    let raw_content =
        fs::read(&index_path).map_err(|e| format!("failed_to_read_account_index: {}", e))?;

    // If file is empty, attempt recovery
    if raw_content.is_empty() {
        crate::modules::logger::log_warn(
            "Account index is empty, attempting recovery from accounts directory",
        );
        let recovered = rebuild_index_from_accounts_in_dir(data_dir)?;
        try_save_recovered_index(data_dir, &index_path, &recovered, None)?;
        return Ok(recovered);
    }

    // Sanitize content: strip BOM and leading NUL bytes
    let sanitized = sanitize_index_content(&raw_content);

    // If sanitized content is empty/whitespace, attempt recovery
    if sanitized.trim().is_empty() {
        crate::modules::logger::log_warn(
            "Account index is empty after sanitization, attempting recovery from accounts directory",
        );
        let recovered = rebuild_index_from_accounts_in_dir(data_dir)?;
        try_save_recovered_index(data_dir, &index_path, &recovered, None)?;
        return Ok(recovered);
    }

    // Try to parse sanitized content
    match serde_json::from_str::<AccountIndex>(&sanitized) {
        Ok(index) => {
            crate::modules::logger::log_info(&format!(
                "Successfully loaded index with {} accounts",
                index.accounts.len()
            ));
            Ok(index)
        }
        Err(parse_err) => {
            crate::modules::logger::log_error(&format!(
                "Failed to parse account index: {}. Attempting recovery from accounts directory",
                parse_err
            ));
            let recovered = rebuild_index_from_accounts_in_dir(data_dir)?;
            try_save_recovered_index(data_dir, &index_path, &recovered, Some(&raw_content))?;
            Ok(recovered)
        }
    }
}

/// Save account index to a specific directory (internal helper)
fn save_account_index_in_dir(data_dir: &PathBuf, index: &AccountIndex) -> Result<(), String> {
    let index_path = data_dir.join(ACCOUNTS_INDEX);

    let content = serde_json::to_string_pretty(index)
        .map_err(|e| format!("failed_to_serialize_account_index: {}", e))?;

    crate::utils::fs::write_atomic(&index_path, content.as_bytes())
        .map_err(|e| format!("failed_to_save_account_index: {}", e))
}

/// Rebuild AccountIndex by scanning accounts/*.json files in specific directory
fn rebuild_index_from_accounts_in_dir(data_dir: &PathBuf) -> Result<AccountIndex, String> {
    let accounts_dir = data_dir.join(ACCOUNTS_DIR);
    let mut summaries = Vec::new();

    if accounts_dir.exists() {
        if let Ok(entries) = fs::read_dir(&accounts_dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.extension().map_or(false, |ext| ext == "json") {
                    if let Some(account_id) = path.file_stem().and_then(|s| s.to_str()) {
                        match load_account_at_path(&path) {
                            Ok(account) => {
                                summaries.push(AccountSummary {
                                    id: account.id,
                                    email: account.email,
                                    name: account.name,
                                    disabled: account.disabled,
                                    proxy_disabled: account.proxy_disabled,
                                    protected_models: account.protected_models,
                                    created_at: account.created_at,
                                    last_used: account.last_used,
                                });
                            }
                            Err(e) => {
                                crate::modules::logger::log_warn(&format!(
                                    "Failed to load account {} during recovery: {}",
                                    account_id, e
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    // Sort by last_used desc, then by email for deterministic order
    summaries.sort_by(|a, b| {
        b.last_used
            .cmp(&a.last_used)
            .then_with(|| a.email.cmp(&b.email))
    });

    let current_account_id = summaries.first().map(|s| s.id.clone());

    crate::modules::logger::log_info(&format!(
        "Rebuilt index from accounts directory: {} accounts recovered",
        summaries.len()
    ));

    Ok(AccountIndex {
        version: "2.0".to_string(),
        accounts: summaries,
        current_account_id,
        current_target_ide: None,
        current_classic_account_id: None,
        current_ide_account_id: None,
        current_agy_account_id: None,
    })
}

/// Load account from a specific path with self-healing support for trailing characters/corrupted suffixes
fn load_account_at_path(account_path: &PathBuf) -> Result<Account, String> {
    let content = fs::read_to_string(account_path)
        .map_err(|e| format!("failed_to_read_account_data: {}", e))?;

    let mut account = match serde_json::from_str::<Account>(&content) {
        Ok(account) => account,
        Err(e) => {
            let err_msg = e.to_string();
            // Self-healing attempt: handle trailing characters / extra closing brackets
            if err_msg.contains("trailing characters")
                || err_msg.contains("trailing comma")
                || err_msg.contains("trailing")
            {
                let mut de = serde_json::Deserializer::from_str(&content);
                if let Ok(account) = serde::Deserialize::deserialize(&mut de) {
                    crate::modules::logger::log_warn(&format!(
                        "Self-healing account JSON at {:?}: recovered valid account data from trailing characters, saving clean file",
                        account_path
                    ));
                    let _ = save_account_at_path(account_path, &account);
                    return Ok(account);
                }
            }
            return Err(format!("failed_to_parse_account_data: {}", err_msg));
        }
    };

    // Self-healing: if subscription_tier is missing or unnormalized, heal it and persist to disk
    if let Some(ref mut quota) = account.quota {
        let original_tier = quota.subscription_tier.clone();
        quota.ensure_subscription_tier();
        if quota.subscription_tier != original_tier {
            crate::modules::logger::log_info(&format!(
                "Self-healing subscription tier for account {} ({:?} -> {:?})",
                account.email, original_tier, quota.subscription_tier
            ));
            let _ = save_account_at_path(account_path, &account);
        }
    }

    Ok(account)
}

/// Load account index with recovery support
pub fn load_account_index() -> Result<AccountIndex, String> {
    let data_dir = get_data_dir()?;
    load_account_index_in_dir(&data_dir)
}

/// Strip only leading padding: NULs and BOMs can occur in either order (upstream #3055).
/// A missed prefix triggers index rebuilding and can discard the active selection.
fn sanitize_index_content(raw: &[u8]) -> String {
    String::from_utf8_lossy(raw)
        .trim_start_matches(['\0', '\u{feff}', ' ', '\t', '\r', '\n'])
        .to_owned()
}

/// Best-effort save of recovered index without deadlocking
fn try_save_recovered_index(
    data_dir: &PathBuf,
    _index_path: &PathBuf,
    index: &AccountIndex,
    corrupt_content: Option<&[u8]>,
) -> Result<(), String> {
    // Backup corrupt file if content provided
    if let Some(content) = corrupt_content {
        let timestamp = chrono::Utc::now().timestamp();
        let backup_name = format!("accounts.json.corrupt-{}-{}", timestamp, Uuid::new_v4());
        let backup_path = data_dir.join(&backup_name);
        if let Err(e) = crate::utils::fs::write_atomic(&backup_path, content) {
            crate::modules::logger::log_warn(&format!(
                "Failed to backup corrupt index to {}: {}",
                backup_name, e
            ));
        } else {
            crate::modules::logger::log_info(&format!(
                "Backed up corrupt index to {}",
                backup_name
            ));
        }
    }

    // Try to acquire lock without blocking - if we can't get it, skip saving
    match ACCOUNT_INDEX_LOCK.try_lock() {
        Ok(_guard) => {
            if let Err(e) = save_account_index_in_dir(data_dir, index) {
                crate::modules::logger::log_warn(&format!(
                    "Failed to save recovered index: {}. Will retry on next load.",
                    e
                ));
            } else {
                crate::modules::logger::log_info("Successfully saved recovered index");
            }
        }
        Err(_) => {
            crate::modules::logger::log_warn(
                "Could not acquire lock to save recovered index. Will retry on next load.",
            );
        }
    }

    Ok(())
}

/// Save account index (atomic write)
pub fn save_account_index(index: &AccountIndex) -> Result<(), String> {
    let data_dir = get_data_dir()?;
    save_account_index_in_dir(&data_dir, index)
}

/// Load account data
pub fn load_account(account_id: &str) -> Result<Account, String> {
    let accounts_dir = get_accounts_dir()?;
    let account_path = accounts_dir.join(format!("{}.json", account_id));
    load_account_at_path(&account_path)
}

/// Save account data at specific file path (thread-safe and atomic)
fn save_account_at_path(account_path: &PathBuf, account: &Account) -> Result<(), String> {
    let _lock = get_account_lock(&account.id);
    let _guard = _lock.lock().unwrap();

    let content = serde_json::to_string_pretty(account)
        .map_err(|e| format!("failed_to_serialize_account_data: {}", e))?;

    crate::utils::fs::write_atomic(account_path, content.as_bytes())
        .map_err(|e| format!("failed_to_save_account_file: {}", e))
}

/// Save account data (thread-safe and atomic)
pub fn save_account(account: &Account) -> Result<(), String> {
    let accounts_dir = get_accounts_dir()?;
    let account_path = accounts_dir.join(format!("{}.json", account.id));
    save_account_at_path(&account_path, account)
}

/// List all accounts
pub fn list_accounts() -> Result<Vec<Account>, String> {
    crate::modules::logger::log_info("Listing accounts...");
    let index = load_account_index()?;
    let mut accounts = Vec::new();

    for summary in &index.accounts {
        match load_account(&summary.id) {
            Ok(account) => accounts.push(account),
            Err(e) => {
                crate::modules::logger::log_error(&format!(
                    "Failed to load account {}: {}",
                    summary.id, e
                ));
                // [FIX #929] Removed auto-repair logic.
                // We no longer silently delete account IDs from the index if the file is missing.
                // This prevents account loss during version upgrades or temporary FS issues.
            }
        }
    }

    if let Err(error) = crate::modules::token_stats::populate_weekly_usage(&mut accounts) {
        tracing::warn!("Weekly token usage unavailable: {}", error);
    }
    Ok(accounts)
}

/// Add account
pub fn add_account(
    email: String,
    name: Option<String>,
    token: TokenData,
) -> Result<Account, String> {
    let _lock = ACCOUNT_INDEX_LOCK
        .lock()
        .map_err(|e| format!("failed_to_acquire_lock: {}", e))?;
    let mut index = load_account_index()?;

    // Check if account already exists
    if index.accounts.iter().any(|s| s.email == email) {
        return Err(format!("Account already exists: {}", email));
    }

    // Create new account
    let account_id = Uuid::new_v4().to_string();
    let mut account = Account::new(account_id.clone(), email.clone(), token);
    account.name = name.clone();

    // Save account data
    save_account(&account)?;

    // Update index
    index.accounts.push(AccountSummary {
        id: account.id.clone(),
        email: account.email.clone(),
        name: account.name.clone(),
        disabled: account.disabled,
        proxy_disabled: account.proxy_disabled,
        protected_models: account.protected_models.clone(),
        created_at: account.created_at,
        last_used: account.last_used,
    });

    // If first account, set as current
    if index.current_account_id.is_none() {
        index.current_account_id = Some(account_id);
    }

    save_account_index(&index)?;

    Ok(account)
}

/// Add or update account
pub fn upsert_account(
    email: String,
    name: Option<String>,
    token: TokenData,
) -> Result<Account, String> {
    let _lock = ACCOUNT_INDEX_LOCK
        .lock()
        .map_err(|e| format!("failed_to_acquire_lock: {}", e))?;
    let mut index = load_account_index()?;

    // Find account ID if exists
    let existing_account_id = index
        .accounts
        .iter()
        .find(|s| s.email == email)
        .map(|s| s.id.clone());

    if let Some(account_id) = existing_account_id {
        // Update existing account
        match load_account(&account_id) {
            Ok(mut account) => {
                let old_access_token = account.token.access_token.clone();
                let old_refresh_token = account.token.refresh_token.clone();
                account.token = token;
                account.name = name.clone();
                // If an account was previously disabled (e.g. invalid_grant), any explicit token upsert
                // should re-enable it (user manually updated credentials in the UI).
                if account.disabled
                    && (account.token.refresh_token != old_refresh_token
                        || account.token.access_token != old_access_token)
                {
                    account.disabled = false;
                    account.disabled_reason = None;
                    account.disabled_at = None;
                }
                account.update_last_used();
                save_account(&account)?;

                // Sync name in index
                if let Some(idx_summary) = index.accounts.iter_mut().find(|s| s.id == account_id) {
                    idx_summary.name = name;
                    save_account_index(&index)?;
                }

                return Ok(account);
            }
            Err(e) => {
                crate::modules::logger::log_warn(&format!(
                    "Account {} file missing ({}), recreating...",
                    account_id, e
                ));
                // Index exists but file is missing, recreating
                let mut account = Account::new(account_id.clone(), email.clone(), token);
                account.name = name.clone();
                save_account(&account)?;

                // Sync name in index
                if let Some(idx_summary) = index.accounts.iter_mut().find(|s| s.id == account_id) {
                    idx_summary.name = name;
                    save_account_index(&index)?;
                }

                return Ok(account);
            }
        }
    }

    // Add if not exists
    // Note: add_account will attempt to acquire lock, which would deadlock here.
    // Use an internal version or release lock.

    // Release lock, let add_account handle it
    drop(_lock);
    add_account(email, name, token)
}

/// Delete account
pub fn delete_account(account_id: &str) -> Result<(), String> {
    let _lock = ACCOUNT_INDEX_LOCK
        .lock()
        .map_err(|e| format!("failed_to_acquire_lock: {}", e))?;
    let mut index = load_account_index()?;

    // Remove from index
    let deleted_email = index
        .accounts
        .iter()
        .find(|s| s.id == account_id)
        .map(|s| s.email.clone());
    let original_len = index.accounts.len();
    index.accounts.retain(|s| s.id != account_id);

    if index.accounts.len() == original_len {
        return Err(format!("Account ID not found: {}", account_id));
    }

    if let Some(ref email) = deleted_email {
        crate::models::OfficialModelCatalog::remove_live_account(email);
    }

    // Clear current account if it's being deleted
    if index.current_account_id.as_deref() == Some(account_id) {
        index.current_account_id = index.accounts.first().map(|s| s.id.clone());
    }

    save_account_index(&index)?;

    // Delete account file
    let accounts_dir = get_accounts_dir()?;
    let account_path = accounts_dir.join(format!("{}.json", account_id));

    if account_path.exists() {
        fs::remove_file(&account_path)
            .map_err(|e| format!("failed_to_delete_account_file: {}", e))?;
    }

    // [FIX #1477] Trigger TokenManager cache cleanup signal
    crate::proxy::server::trigger_account_delete(account_id);

    Ok(())
}

/// Batch delete accounts (atomic index operation)
pub fn delete_accounts(account_ids: &[String]) -> Result<(), String> {
    let _lock = ACCOUNT_INDEX_LOCK
        .lock()
        .map_err(|e| format!("failed_to_acquire_lock: {}", e))?;
    let mut index = load_account_index()?;

    let accounts_dir = get_accounts_dir()?;

    for account_id in account_ids {
        if let Some(email) = index
            .accounts
            .iter()
            .find(|s| &s.id == account_id)
            .map(|s| s.email.clone())
        {
            crate::models::OfficialModelCatalog::remove_live_account(&email);
        }
        // Remove from index
        index.accounts.retain(|s| &s.id != account_id);

        // Clear current account if it's being deleted
        if index.current_account_id.as_deref() == Some(account_id) {
            index.current_account_id = None;
        }

        // Delete account file
        let account_path = accounts_dir.join(format!("{}.json", account_id));
        if account_path.exists() {
            let _ = fs::remove_file(&account_path);
        }

        // [FIX #1477] Trigger TokenManager cache cleanup signal
        crate::proxy::server::trigger_account_delete(account_id);
    }

    // If current account is empty, use first one as default
    if index.current_account_id.is_none() {
        index.current_account_id = index.accounts.first().map(|s| s.id.clone());
    }

    save_account_index(&index)
}

/// Reorder account list
/// Update account order in index file based on provided IDs
pub fn reorder_accounts(account_ids: &[String]) -> Result<(), String> {
    let _lock = ACCOUNT_INDEX_LOCK
        .lock()
        .map_err(|e| format!("failed_to_acquire_lock: {}", e))?;
    let mut index = load_account_index()?;

    // Create a map of account ID to summary
    let id_to_summary: std::collections::HashMap<_, _> = index
        .accounts
        .iter()
        .map(|s| (s.id.clone(), s.clone()))
        .collect();

    // Rebuild account list with new order
    let mut new_accounts = Vec::new();
    for id in account_ids {
        if let Some(summary) = id_to_summary.get(id) {
            new_accounts.push(summary.clone());
        }
    }

    // Add accounts missing from new order to the end
    for summary in &index.accounts {
        if !account_ids.contains(&summary.id) {
            new_accounts.push(summary.clone());
        }
    }

    index.accounts = new_accounts;

    crate::modules::logger::log_info(&format!(
        "Account order updated, {} accounts total",
        index.accounts.len()
    ));

    save_account_index(&index)
}

/// Switch current account (Core Logic)
pub async fn switch_account(
    account_id: &str,
    target_ide: Option<&str>,
    integration: &(impl modules::integration::SystemIntegration + ?Sized),
) -> Result<(), String> {
    use crate::modules::oauth;

    let index = {
        let _lock = ACCOUNT_INDEX_LOCK
            .lock()
            .map_err(|e| format!("failed_to_acquire_lock: {}", e))?;
        load_account_index()?
    };

    // 1. Verify account exists
    if !index.accounts.iter().any(|s| s.id == account_id) {
        return Err(format!("Account not found: {}", account_id));
    }

    let mut account = load_account(account_id)?;
    crate::modules::logger::log_info(&format!(
        "Switching to account: {} (ID: {}) (target_ide: {:?})",
        account.email, account.id, target_ide
    ));

    // 2. Ensure token is valid before switch. Surface clearer hints for known account-state failures.
    let fresh_token = match oauth::ensure_fresh_token(&account.token, Some(&account.id)).await {
        Ok(token) => token,
        Err(e) => {
            if is_account_access_blocked_message(&e) {
                mark_validation_blocked(&mut account, &e);
            }
            return Err(format_switch_refresh_error(&e));
        }
    };

    // If Token updated, save back to account file
    if fresh_token.access_token != account.token.access_token {
        account.token = fresh_token.clone();
        save_account(&account)?;
    }

    ensure_enterprise_project_ready(&mut account).await?;

    // [FIX] Ensure account has a device profile for isolation
    if account.device_profile.is_none() {
        crate::modules::logger::log_info(&format!(
            "Account {} has no bound fingerprint, generating new one for isolation...",
            account.email
        ));
        let new_profile = modules::device::generate_profile();
        apply_profile_to_account(
            &mut account,
            new_profile.clone(),
            Some("auto_generated".to_string()),
            true,
        )?;
    }

    // 3. Execute platform-specific system integration (Close proc, Inject DB, Start proc, etc.)
    integration.on_account_switch(&account, target_ide).await?;

    // 4. Update tool internal state
    set_current_account_id_with_target(account_id, target_ide)?;

    account.update_last_used();
    save_account(&account)?;

    crate::modules::logger::log_info(&format!(
        "Account switch core logic completed: {}",
        account.email
    ));

    Ok(())
}

fn is_enterprise_client(client_key: Option<&str>) -> bool {
    client_key
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .map(|key| key.eq_ignore_ascii_case("antigravity_enterprise"))
        .unwrap_or(false)
}

fn normalize_project_id(project_id: Option<&str>) -> Option<String> {
    project_id
        .map(str::trim)
        .filter(|pid| !pid.is_empty())
        .map(ToOwned::to_owned)
}

async fn ensure_enterprise_project_ready(account: &mut Account) -> Result<(), String> {
    if !is_enterprise_client(account.token.oauth_client_key.as_deref()) {
        return Ok(());
    }

    if normalize_project_id(account.token.project_id.as_deref()).is_some() {
        return Ok(());
    }

    crate::modules::logger::log_warn(&format!(
        "Account {} is using enterprise OAuth client but missing project_id. Trying to resolve before switch...",
        account.email
    ));

    match crate::proxy::project_resolver::fetch_project_id(&account.token.access_token).await {
        Ok(project_id) => {
            crate::modules::logger::log_info(&format!(
                "Resolved enterprise project_id for {}: {}",
                account.email, project_id
            ));
            account.token.project_id = Some(project_id);
            save_account(account)?;
            Ok(())
        }
        Err(e) => {
            crate::modules::logger::log_warn(&format!(
                "Account {} is currently missing enterprise project_id and auto-resolve failed ({}). Allowing switch to proceed, but certain enterprise features may be limited.",
                account.email, e
            ));
            Ok(())
        }
    }
}

fn is_rate_limit_error(err: &crate::error::AppError) -> bool {
    match err {
        crate::error::AppError::Network(_, Some(status)) => *status == 429,
        crate::error::AppError::Unknown(msg)
        | crate::error::AppError::OAuth(msg)
        | crate::error::AppError::Account(msg)
        | crate::error::AppError::Config(msg) => {
            let lower = msg.to_lowercase();
            lower.contains("429")
                || lower.contains("too many requests")
                || lower.contains("resource_exhausted")
                || lower.contains("resource has been exhausted")
        }
        _ => false,
    }
}

fn recover_cached_quota_on_rate_limit(
    account: &Account,
    err: &crate::error::AppError,
) -> Option<QuotaData> {
    if !is_rate_limit_error(err) {
        return None;
    }

    let cached = account.quota.clone()?;
    if cached.models.is_empty() {
        return None;
    }

    Some(cached)
}

fn is_validation_required_error(err: &crate::error::AppError) -> bool {
    let text = err.to_string().to_lowercase();
    text.contains("verify your account")
        || text.contains("further action is required")
        || text.contains("validation_url")
        || text.contains("appeal_url")
        || text.contains("validation required")
}

fn is_account_access_blocked_message(message: &str) -> bool {
    let text = message.to_lowercase();
    text.contains("verify your account")
        || text.contains("further action is required")
        || text.contains("validation_url")
        || text.contains("appeal_url")
        || text.contains("validation required")
        || text.contains("unauthorized_client")
        || text.contains("invalid_client")
        || text.contains("invalid_grant")
        || text.contains("resource_exhausted")
        || text.contains("resource has been exhausted")
}

fn format_switch_refresh_error(message: &str) -> String {
    let lower = message.to_lowercase();

    if lower.contains("unauthorized_client")
        || lower.contains("invalid_client")
        || lower.contains("invalid_grant")
    {
        return format!(
            "Token refresh failed: OAuth client is not authorized for this account. Please sign in again in Antigravity-Manager and complete authorization/verification. Raw error: {}",
            message
        );
    }

    if lower.contains("verify your account")
        || lower.contains("further action is required")
        || lower.contains("validation_url")
        || lower.contains("appeal_url")
        || lower.contains("validation required")
    {
        return format!(
            "Token refresh failed: account requires additional verification. Please finish verification in Antigravity, then retry account switch. Raw error: {}",
            message
        );
    }

    if lower.contains("resource_exhausted") || lower.contains("resource has been exhausted") {
        return format!(
            "Token refresh failed: account is rate-limited or temporarily restricted (RESOURCE_EXHAUSTED). Please retry later. Raw error: {}",
            message
        );
    }

    format!("Token refresh failed: {}", message)
}

fn format_rate_limit_block_reason(err: &crate::error::AppError) -> String {
    format!(
        "Account is temporarily rate-limited or risk-controlled (RESOURCE_EXHAUSTED). Please cool down and retry later. Raw error: {}",
        err
    )
}

fn extract_action_url(reason: &str) -> Option<String> {
    fn normalize(raw: &str) -> String {
        raw.replace("\\/", "/")
            .replace("\\u0026", "&")
            .replace("\\u003d", "=")
            .replace("&amp;", "&")
            .trim()
            .trim_end_matches(|c: char| matches!(c, ',' | '"' | '\\' | '}' | ']'))
            .to_string()
    }

    fn from_value(parsed: &serde_json::Value) -> Option<String> {
        let error = parsed.get("error").unwrap_or(parsed);

        if let Some(url) = error
            .get("details")
            .and_then(|d| d.as_array())
            .and_then(|arr| {
                arr.iter().find_map(|item| {
                    item.get("metadata").and_then(|m| {
                        m.get("validation_url")
                            .or_else(|| m.get("appeal_url"))
                            .and_then(|u| u.as_str())
                    })
                })
            })
        {
            return Some(normalize(url));
        }

        if let Some(url) = error
            .get("validation_url")
            .or_else(|| error.get("appeal_url"))
            .and_then(|u| u.as_str())
        {
            return Some(normalize(url));
        }

        if let Some(url) = error
            .get("details")
            .and_then(|d| d.as_array())
            .and_then(|arr| arr.iter().find_map(|item| item.get("links")))
            .and_then(|links| links.as_array())
            .and_then(|arr| arr.first())
            .and_then(|item| item.get("url"))
            .and_then(|u| u.as_str())
        {
            return Some(normalize(url));
        }

        None
    }

    let parsed = serde_json::from_str::<serde_json::Value>(reason)
        .ok()
        .or_else(|| {
            let start = reason.find('{')?;
            let end = reason.rfind('}')?;
            if end <= start {
                return None;
            }
            serde_json::from_str::<serde_json::Value>(&reason[start..=end]).ok()
        });

    if let Some(parsed) = parsed {
        if let Some(url) = from_value(&parsed) {
            return Some(url);
        }

        if let Some(inner) = parsed.get("error").and_then(|v| v.as_str()) {
            if let Ok(inner_parsed) = serde_json::from_str::<serde_json::Value>(inner) {
                if let Some(url) = from_value(&inner_parsed) {
                    return Some(url);
                }
            }
        }
    }

    AccountBanInfo::extract_url_from_text(reason)
}

fn bump_system_lock_revision(account: &mut Account) {
    account.system_lock_revision = account.system_lock_revision.saturating_add(1);
}

fn apply_validation_block(account: &mut Account, reason: &str, observed_at: i64) {
    let extracted_url = extract_action_url(reason);

    account.validation_blocked = true;
    account.validation_blocked_until = Some(observed_at + (10 * 60));
    account.validation_blocked_at = Some(observed_at);
    account.validation_blocked_reason = Some(reason.to_string());
    account.probe_state = Some(crate::models::AccountProbeState::ValidationRequired);
    bump_system_lock_revision(account);
    account.validation_url = extracted_url;

    account.proxy_disabled = true;
    let existing_kind =
        classify_lock_reason(account.proxy_disabled_reason.as_deref().unwrap_or(""));
    if account.manual_proxy_disabled {
        account.proxy_disabled_reason = Some("manual".to_string());
    } else if !matches!(
        existing_kind,
        AccountLockKind::HardForbidden | AccountLockKind::Banned
    ) {
        account.proxy_disabled_reason = Some("validation_required".to_string());
    }
    account.proxy_disabled_at = Some(observed_at);

    if let Some(ref mut q) = account.quota {
        q.is_forbidden = true;
        let existing_kind = classify_lock_reason(q.forbidden_reason.as_deref().unwrap_or(""));
        if !matches!(
            existing_kind,
            AccountLockKind::HardForbidden | AccountLockKind::Banned
        ) {
            q.forbidden_reason = Some(reason.to_string());
        }
    } else {
        let mut q = QuotaData::new();
        q.last_updated = observed_at;
        q.is_forbidden = true;
        q.forbidden_reason = Some(reason.to_string());
        account.quota = Some(q);
    }
}

fn clear_validation_block_state(account: &mut Account) {
    account.validation_blocked = false;
    account.validation_blocked_until = None;
    account.validation_blocked_at = None;
    account.validation_blocked_reason = None;
    account.validation_url = None;

    let is_hard_lock = account.banned
        || (account.proxy_disabled
            && account
                .proxy_disabled_reason
                .as_deref()
                .is_some_and(|reason| {
                    matches!(
                        classify_lock_reason(reason),
                        AccountLockKind::Banned | AccountLockKind::HardForbidden
                    )
                }))
        || account.quota.as_ref().is_some_and(|quota| {
            quota.is_forbidden
                && quota.forbidden_reason.as_deref().is_some_and(|reason| {
                    matches!(
                        classify_lock_reason(reason),
                        AccountLockKind::Banned | AccountLockKind::HardForbidden
                    )
                })
        });

    if !is_hard_lock {
        if let Some(ref mut q) = account.quota {
            q.is_forbidden = false;
            q.forbidden_reason = None;
        }
        if account.proxy_disabled
            && account
                .proxy_disabled_reason
                .as_deref()
                .is_some_and(|reason| classify_lock_reason(reason) == AccountLockKind::Validation)
        {
            if account.manual_proxy_disabled {
                account.proxy_disabled = true;
                account.proxy_disabled_reason = Some("manual".to_string());
            } else {
                account.proxy_disabled = false;
                account.proxy_disabled_reason = None;
                account.proxy_disabled_at = None;
            }
        }
    }
}

pub fn mark_account_validation_blocked(
    account_id: &str,
    block_until: i64,
    reason: &str,
) -> Result<(), String> {
    let _lock = ACCOUNT_INDEX_LOCK
        .lock()
        .map_err(|e| format!("failed_to_acquire_lock: {}", e))?;

    let mut account = load_account(account_id)?;

    apply_validation_block(&mut account, reason, chrono::Utc::now().timestamp());
    account.validation_blocked_until = Some(block_until);

    save_account(&account)?;

    if let Ok(mut index) = load_account_index() {
        if let Some(summary) = index.accounts.iter_mut().find(|a| a.id == account_id) {
            summary.proxy_disabled = account.proxy_disabled;
            let _ = save_account_index(&index);
        }
    }

    crate::proxy::server::trigger_account_reload(account_id);
    crate::modules::log_bridge::emit_accounts_refreshed();
    Ok(())
}

fn mark_validation_blocked(account: &mut Account, reason: &str) {
    if account.validation_blocked && account.validation_blocked_reason.as_deref() == Some(reason) {
        return;
    }

    let now = chrono::Utc::now().timestamp();
    if let Err(e) = mark_account_validation_blocked(&account.id, now + 600, reason) {
        crate::modules::logger::log_warn(&format!(
            "Failed to persist validation_blocked state for {}: {}",
            account.email, e
        ));
    } else if let Ok(reloaded) = load_account(&account.id) {
        *account = reloaded;
    }
}

fn apply_ban_state(account: &mut Account, info: &AccountBanInfo, now: i64) {
    account.banned = true;
    account.banned_code = Some(info.code.clone());
    account.banned_reason = Some(info.message.clone());
    account.banned_at = Some(now);
    account.ban_appeal_url = info.appeal_url.clone();
    bump_system_lock_revision(account);

    account.proxy_disabled = true;
    account.proxy_disabled_reason = Some(format!("banned: {}", info.code));
    account.proxy_disabled_at = Some(now);

    if let Some(url) = info.appeal_url.clone() {
        account.validation_url = Some(url);
    }

    if let Some(ref mut quota) = account.quota {
        quota.is_forbidden = true;
        quota.forbidden_reason = Some(info.message.clone());
        quota.models.clear();
        quota.quota_groups = None;
    } else {
        account.quota = Some(QuotaData {
            models: Vec::new(),
            last_updated: now,
            subscription_tier: None,
            is_forbidden: true,
            forbidden_reason: Some(info.message.clone()),
            model_forwarding_rules: std::collections::HashMap::new(),
            quota_groups: None,
        });
    }
}

fn clear_ban_state(account: &mut Account, now: i64) {
    let previous_appeal_url = account.ban_appeal_url.clone();
    account.banned = false;
    account.banned_code = None;
    account.banned_reason = None;
    account.banned_at = None;
    account.ban_appeal_url = None;
    account.last_ban_probed_at = Some(now);
    account.probe_state = Some(crate::models::AccountProbeState::Healthy);

    if account.manual_proxy_disabled {
        account.proxy_disabled = true;
        account.proxy_disabled_reason = Some("manual".to_string());
        account.proxy_disabled_at = Some(now);
    } else if account.proxy_disabled
        && account
            .proxy_disabled_reason
            .as_deref()
            .is_some_and(|reason| reason.starts_with("banned:"))
    {
        account.proxy_disabled = false;
        account.proxy_disabled_reason = None;
        account.proxy_disabled_at = None;
    }

    if account.validation_url.is_some() && account.validation_url == previous_appeal_url {
        account.validation_url = None;
    }
    if let Some(ref mut quota) = account.quota {
        quota.is_forbidden = false;
        quota.forbidden_reason = None;
    }
}

#[allow(dead_code)]
pub fn mark_account_banned(account_id: &str, info: &AccountBanInfo) -> Result<bool, String> {
    let _lock = ACCOUNT_INDEX_LOCK
        .lock()
        .map_err(|e| format!("failed_to_acquire_lock: {}", e))?;

    let mut account = load_account(account_id)?;
    let now = chrono::Utc::now().timestamp();
    let changed = !account.banned
        || account.banned_code.as_deref() != Some(info.code.as_str())
        || account.banned_reason.as_deref() != Some(info.message.as_str())
        || account.ban_appeal_url != info.appeal_url;

    apply_ban_state(&mut account, info, now);
    account.last_ban_probed_at = Some(now);
    account.probe_state = Some(crate::models::AccountProbeState::Banned);
    save_account(&account)?;

    if let Ok(mut index) = load_account_index() {
        if let Some(summary) = index.accounts.iter_mut().find(|a| a.id == account_id) {
            summary.proxy_disabled = true;
            let _ = save_account_index(&index);
        }
    }

    crate::proxy::server::trigger_account_reload(account_id);
    if changed {
        crate::modules::logger::log_warn(&format!(
            "🚫 [Ban] Account {} marked as banned: {} - {}",
            account.email, info.code, info.message
        ));
        crate::modules::log_bridge::emit_accounts_refreshed();
    }

    Ok(changed)
}

#[allow(dead_code)]
pub fn clear_account_ban(account_id: &str) -> Result<bool, String> {
    let _lock = ACCOUNT_INDEX_LOCK
        .lock()
        .map_err(|e| format!("failed_to_acquire_lock: {}", e))?;

    let mut account = load_account(account_id)?;
    if !account.banned {
        return Ok(false);
    }

    clear_ban_state(&mut account, chrono::Utc::now().timestamp());
    save_account(&account)?;

    if let Ok(mut index) = load_account_index() {
        if let Some(summary) = index.accounts.iter_mut().find(|a| a.id == account_id) {
            summary.proxy_disabled = account.proxy_disabled;
            let _ = save_account_index(&index);
        }
    }

    crate::proxy::server::trigger_account_reload(account_id);
    crate::modules::logger::log_info(&format!(
        "✅ [Ban] Account {} recovered; ban state cleared",
        account.email
    ));
    crate::modules::log_bridge::emit_accounts_refreshed();

    Ok(true)
}

fn is_model_scoped_forbidden_reason(reason: &str) -> bool {
    if crate::models::account::is_non_account_403_error(reason) {
        return false;
    }
    let lower = reason.to_lowercase();
    if lower.contains("validation_required")
        || lower.contains("challenge")
        || lower.contains("verify your account")
        || lower.contains("location")
        || lower.contains("quota project")
    {
        return false;
    }
    forbidden_model_scope(reason).is_some() || lower.contains("model")
}

/// 是否存在可由数据面推理探针 `Healthy` 解除的账号级 403 锁。
fn has_non_model_forbidden_lock(account: &Account) -> bool {
    if account.banned {
        return false;
    }

    let mut has_hard_lock = false;
    let mut has_model_scope = false;

    if account.proxy_disabled {
        if let Some(reason) = account.proxy_disabled_reason.as_deref() {
            if classify_lock_reason(reason) == AccountLockKind::HardForbidden
                || crate::models::account::is_non_account_403_error(reason)
            {
                has_hard_lock = true;
                has_model_scope |= is_model_scoped_forbidden_reason(reason);
            }
        }
    }

    if let Some(quota) = account.quota.as_ref() {
        if quota.is_forbidden {
            if let Some(reason) = quota.forbidden_reason.as_deref() {
                if classify_lock_reason(reason) != AccountLockKind::Validation {
                    has_hard_lock = true;
                    has_model_scope |= is_model_scoped_forbidden_reason(reason);
                }
            } else {
                has_hard_lock = true;
            }
        }
    }

    has_hard_lock && !has_model_scope
}

fn clear_non_model_forbidden_state(account: &mut Account) {
    if account.banned {
        return;
    }

    let had_forbidden = account.quota.as_ref().is_some_and(|q| q.is_forbidden);
    if account.manual_proxy_disabled {
        account.proxy_disabled = true;
        account.proxy_disabled_reason = Some("manual".to_string());
        account.proxy_disabled_at = Some(chrono::Utc::now().timestamp());
    } else if account.proxy_disabled
        && (account
            .proxy_disabled_reason
            .as_deref()
            .is_some_and(|reason| {
                classify_lock_reason(reason) == AccountLockKind::HardForbidden
                    || crate::models::account::is_non_account_403_error(reason)
            })
            || (account.proxy_disabled_reason.is_none() && had_forbidden))
    {
        account.proxy_disabled = false;
        account.proxy_disabled_reason = None;
        account.proxy_disabled_at = None;
    }

    if let Some(quota) = account.quota.as_mut() {
        if quota.is_forbidden {
            quota.is_forbidden = false;
            quota.forbidden_reason = None;
        }
    }
}

fn quota_with_lock(account: &Account, reason: String) -> QuotaData {
    let mut quota = account.quota.clone().unwrap_or_default();
    quota.is_forbidden = true;
    quota.forbidden_reason = Some(reason);
    quota
}

fn forbidden_quota_for_validation(account: &Account, reason: &str) -> QuotaData {
    quota_with_lock(account, reason.to_string())
}

fn forbidden_quota_for_ban(account: &Account, info: &AccountBanInfo) -> QuotaData {
    let mut forbidden = QuotaData::new();
    forbidden.is_forbidden = true;
    forbidden.forbidden_reason = Some(info.message.clone());
    forbidden.subscription_tier = account
        .quota
        .as_ref()
        .and_then(|quota| quota.subscription_tier.clone());
    forbidden
}

struct ProbeCommit {
    blocked_quota: Option<QuotaData>,
}

fn blocked_quota_for_current_lock(account: &Account) -> Option<QuotaData> {
    if account.banned {
        let info = account
            .ban_info()
            .unwrap_or_else(|| crate::models::AccountBanInfo {
                code: "BANNED".to_string(),
                message: "Account remains banned".to_string(),
                appeal_url: account.ban_appeal_url.clone(),
            });
        return Some(forbidden_quota_for_ban(account, &info));
    }
    if account.validation_blocked {
        let reason = account
            .validation_blocked_reason
            .clone()
            .unwrap_or_else(|| "VALIDATION_REQUIRED".to_string());
        return Some(quota_with_lock(account, reason));
    }
    if has_non_model_forbidden_lock(account)
        || account.quota.as_ref().is_some_and(|q| q.is_forbidden)
    {
        let reason = account
            .quota
            .as_ref()
            .and_then(|q| q.forbidden_reason.clone())
            .or_else(|| account.proxy_disabled_reason.clone())
            .unwrap_or_else(|| "Forbidden (403)".to_string());
        return Some(quota_with_lock(account, reason));
    }
    None
}

fn apply_probe_outcome(
    account: &mut Account,
    outcome: crate::modules::quota::BanProbeOutcome,
    observed_at: i64,
    starting_lock_revision: u64,
) -> ProbeCommit {
    match outcome {
        crate::modules::quota::BanProbeOutcome::Banned(info) => {
            apply_ban_state(account, &info, observed_at);
            ProbeCommit {
                blocked_quota: Some(forbidden_quota_for_ban(account, &info)),
            }
        }
        crate::modules::quota::BanProbeOutcome::ValidationRequired(reason) => {
            apply_validation_block(account, &reason, observed_at);
            ProbeCommit {
                blocked_quota: Some(forbidden_quota_for_validation(account, &reason)),
            }
        }
        crate::modules::quota::BanProbeOutcome::Healthy => {
            if account.system_lock_revision == starting_lock_revision {
                let was_locked = account.validation_blocked
                    || account.banned
                    || has_non_model_forbidden_lock(account);
                if account.validation_blocked {
                    clear_validation_block_state(account);
                }
                if account.banned {
                    clear_ban_state(account, observed_at);
                }
                if has_non_model_forbidden_lock(account) {
                    clear_non_model_forbidden_state(account);
                }
                if was_locked {
                    crate::modules::logger::log_info(&format!(
                        "✅ [Probe] Account {} recovered from account-level 403/ban/validation lock",
                        account.email
                    ));
                }
            }
            ProbeCommit {
                blocked_quota: blocked_quota_for_current_lock(account),
            }
        }
        crate::modules::quota::BanProbeOutcome::Unknown => {
            if !account.banned {
                let legacy_info = account
                    .proxy_disabled_reason
                    .as_deref()
                    .or_else(|| {
                        account
                            .quota
                            .as_ref()
                            .and_then(|quota| quota.forbidden_reason.as_deref())
                    })
                    .filter(|r| !crate::models::account::is_non_account_403_error(r))
                    .and_then(crate::models::AccountBanInfo::classify_text);
                if let Some(info) = legacy_info {
                    apply_ban_state(account, &info, observed_at);
                }
            }
            ProbeCommit {
                blocked_quota: blocked_quota_for_current_lock(account),
            }
        }
    }
}

/// 在共享写锁内重读最新账号并一次写入探针结果，避免覆盖并发请求新增的锁。
async fn commit_probe_outcome(
    account: &mut Account,
    outcome: crate::modules::quota::BanProbeOutcome,
    observed_at: i64,
    starting_lock_revision: u64,
) -> Result<ProbeCommit, String> {
    let account_id = account.id.clone();
    let (latest, commit) = tokio::task::spawn_blocking(move || {
        let _lock = ACCOUNT_INDEX_LOCK
            .lock()
            .map_err(|e| format!("failed_to_acquire_lock: {}", e))?;
        let mut latest = load_account(&account_id)?;
        let incoming_severity = match &outcome {
            crate::modules::quota::BanProbeOutcome::Banned(_) => 2,
            crate::modules::quota::BanProbeOutcome::ValidationRequired(_) => 1,
            crate::modules::quota::BanProbeOutcome::Healthy
            | crate::modules::quota::BanProbeOutcome::Unknown => 0,
        };
        let existing_severity = match latest.probe_state {
            Some(crate::models::AccountProbeState::Banned) => 2,
            Some(crate::models::AccountProbeState::ValidationRequired) => 1,
            Some(crate::models::AccountProbeState::Unknown)
                if latest.banned && latest.banned_at == Some(observed_at) =>
            {
                2
            }
            Some(crate::models::AccountProbeState::Unknown)
                if latest.validation_blocked
                    && latest.validation_blocked_at == Some(observed_at) =>
            {
                1
            }
            _ => 0,
        };
        let same_second_newer_lock =
            latest.last_ban_probed_at == Some(observed_at) && existing_severity > incoming_severity;
        if latest
            .last_ban_probed_at
            .is_some_and(|previous| previous > observed_at)
            || same_second_newer_lock
        {
            return Ok::<(Account, ProbeCommit), String>((
                latest.clone(),
                ProbeCommit {
                    blocked_quota: blocked_quota_for_current_lock(&latest),
                },
            ));
        }
        let observation = match &outcome {
            crate::modules::quota::BanProbeOutcome::Healthy => {
                crate::models::AccountProbeState::Healthy
            }
            crate::modules::quota::BanProbeOutcome::ValidationRequired(_) => {
                crate::models::AccountProbeState::ValidationRequired
            }
            crate::modules::quota::BanProbeOutcome::Banned(_) => {
                crate::models::AccountProbeState::Banned
            }
            crate::modules::quota::BanProbeOutcome::Unknown => {
                crate::models::AccountProbeState::Unknown
            }
        };
        if observation == crate::models::AccountProbeState::Unknown {
            // 网络错误和不明确的响应不消耗探针冷却期。
            latest.probe_state = Some(observation);
        } else {
            latest.merge_probe_observation(observed_at, observation);
        }
        let commit = apply_probe_outcome(&mut latest, outcome, observed_at, starting_lock_revision);
        save_account(&latest)?;
        if let Ok(mut index) = load_account_index() {
            if let Some(summary) = index.accounts.iter_mut().find(|a| a.id == latest.id) {
                summary.proxy_disabled = latest.proxy_disabled;
                summary.disabled = latest.disabled;
                let _ = save_account_index(&index);
            }
        }
        Ok::<(Account, ProbeCommit), String>((latest, commit))
    })
    .await
    .map_err(|e| format!("probe commit task panicked: {}", e))??;

    *account = latest;
    crate::proxy::server::trigger_account_reload(&account.id);
    crate::modules::log_bridge::emit_accounts_refreshed();
    Ok(commit)
}

/// 对验证锁账号执行一次权威数据面重探，并在真实账号文件上合并结果。
#[allow(dead_code)]
pub async fn probe_validation_recovery(account_id: &str) -> Result<bool, String> {
    let observed_at = chrono::Utc::now().timestamp();
    probe_validation_recovery_at(account_id, observed_at).await
}

#[allow(dead_code)]
async fn probe_validation_recovery_at(account_id: &str, observed_at: i64) -> Result<bool, String> {
    let mut account = load_account(account_id)?;
    if !account.validation_blocked {
        return Ok(blocked_quota_for_current_lock(&account).is_none());
    }
    let outcome = crate::modules::quota::probe_account_ban(
        &account.token.access_token,
        account.token.project_id.as_deref(),
        Some(account_id),
        Some(&account.email),
    )
    .await;
    let starting_lock_revision = account.system_lock_revision;
    let commit =
        commit_probe_outcome(&mut account, outcome, observed_at, starting_lock_revision).await?;
    Ok(commit.blocked_quota.is_none())
}

#[cfg(test)]
async fn probe_validation_recovery_with<F, Fut>(
    account_id: &str,
    observed_at: i64,
    mut probe: F,
) -> Result<bool, String>
where
    F: FnMut(&str, Option<&str>) -> Fut,
    Fut: std::future::Future<Output = crate::modules::quota::BanProbeOutcome>,
{
    let mut account = load_account(account_id)?;
    if !account.validation_blocked {
        return Ok(blocked_quota_for_current_lock(&account).is_none());
    }
    let outcome = probe(
        &account.token.access_token,
        account.token.project_id.as_deref(),
    )
    .await;
    let starting_lock_revision = account.system_lock_revision;
    let commit =
        commit_probe_outcome(&mut account, outcome, observed_at, starting_lock_revision).await?;
    Ok(commit.blocked_quota.is_none())
}

#[cfg(test)]
fn same_lock_state(current: &Account, before: &Account) -> bool {
    let snapshot = |account: &Account| {
        account
            .quota
            .as_ref()
            .map(|q| (q.forbidden_reason.clone(), q.is_forbidden, q.last_updated))
    };
    !current.disabled
        && current.system_lock_revision == before.system_lock_revision
        && current.manual_proxy_disabled == before.manual_proxy_disabled
        && current.proxy_disabled == before.proxy_disabled
        && current.proxy_disabled_at == before.proxy_disabled_at
        && current.proxy_disabled_reason == before.proxy_disabled_reason
        && current.validation_blocked == before.validation_blocked
        && current.validation_blocked_until == before.validation_blocked_until
        && current.validation_blocked_reason == before.validation_blocked_reason
        && current.validation_url == before.validation_url
        && snapshot(current) == snapshot(before)
}

/// Get device profile info: current storage.json + account bound profile
#[derive(Debug, Serialize)]
pub struct DeviceProfiles {
    pub current_storage: Option<DeviceProfile>,
    pub bound_profile: Option<DeviceProfile>,
    pub history: Vec<DeviceProfileVersion>,
    pub baseline: Option<DeviceProfile>,
}

pub fn get_device_profiles(account_id: &str) -> Result<DeviceProfiles, String> {
    // In headless/Docker mode, storage.json may not exist - handle gracefully
    let current = crate::modules::device::get_storage_path(None)
        .ok()
        .and_then(|path| crate::modules::device::read_profile(&path).ok());
    let account = load_account(account_id)?;
    Ok(DeviceProfiles {
        current_storage: current,
        bound_profile: account.device_profile.clone(),
        history: account.device_history.clone(),
        baseline: crate::modules::device::load_global_original(),
    })
}

/// Bind device profile and write to storage.json immediately
pub fn bind_device_profile(account_id: &str, mode: &str) -> Result<DeviceProfile, String> {
    use crate::modules::device;

    let profile = match mode {
        "capture" => device::read_profile(&device::get_storage_path(None)?)?,
        "generate" => device::generate_profile(),
        _ => return Err("mode must be 'capture' or 'generate'".to_string()),
    };

    let mut account = load_account(account_id)?;
    let _ = device::save_global_original(&profile);
    apply_profile_to_account(&mut account, profile.clone(), Some(mode.to_string()), true)?;

    Ok(profile)
}

/// Bind directly with provided profile
pub fn bind_device_profile_with_profile(
    account_id: &str,
    profile: DeviceProfile,
    label: Option<String>,
) -> Result<DeviceProfile, String> {
    let mut account = load_account(account_id)?;
    let _ = crate::modules::device::save_global_original(&profile);
    apply_profile_to_account(&mut account, profile.clone(), label, true)?;

    Ok(profile)
}

fn apply_profile_to_account(
    account: &mut Account,
    profile: DeviceProfile,
    label: Option<String>,
    add_history: bool,
) -> Result<(), String> {
    account.device_profile = Some(profile.clone());
    if add_history {
        // Clear 'current' flag
        for h in account.device_history.iter_mut() {
            h.is_current = false;
        }
        account.device_history.push(DeviceProfileVersion {
            id: Uuid::new_v4().to_string(),
            created_at: chrono::Utc::now().timestamp(),
            label: label.unwrap_or_else(|| "generated".to_string()),
            profile: profile.clone(),
            is_current: true,
        });
    }
    save_account(account)?;
    Ok(())
}

/// List available device profile versions for an account (including baseline)
pub fn list_device_versions(account_id: &str) -> Result<DeviceProfiles, String> {
    get_device_profiles(account_id)
}

/// Restore device profile by version ID ("baseline" for global original, "current" for current bound)
pub fn restore_device_version(account_id: &str, version_id: &str) -> Result<DeviceProfile, String> {
    let mut account = load_account(account_id)?;

    let target_profile = if version_id == "baseline" {
        crate::modules::device::load_global_original().ok_or("Global original profile not found")?
    } else if let Some(v) = account.device_history.iter().find(|v| v.id == version_id) {
        v.profile.clone()
    } else if version_id == "current" {
        account
            .device_profile
            .clone()
            .ok_or("No currently bound profile")?
    } else {
        return Err("Device profile version not found".to_string());
    };

    account.device_profile = Some(target_profile.clone());
    for h in account.device_history.iter_mut() {
        h.is_current = h.id == version_id;
    }
    save_account(&account)?;
    Ok(target_profile)
}

/// Delete specific historical device profile (baseline cannot be deleted)
pub fn delete_device_version(account_id: &str, version_id: &str) -> Result<(), String> {
    if version_id == "baseline" {
        return Err("Original profile cannot be deleted".to_string());
    }
    let mut account = load_account(account_id)?;
    if account
        .device_history
        .iter()
        .any(|v| v.id == version_id && v.is_current)
    {
        return Err("Currently bound profile cannot be deleted".to_string());
    }
    let before = account.device_history.len();
    account.device_history.retain(|v| v.id != version_id);
    if account.device_history.len() == before {
        return Err("Historical device profile not found".to_string());
    }
    save_account(&account)?;
    Ok(())
}
/// Apply account bound device profile to storage.json
pub fn apply_device_profile(account_id: &str) -> Result<DeviceProfile, String> {
    use crate::modules::device;
    let mut account = load_account(account_id)?;
    let profile = account
        .device_profile
        .clone()
        .ok_or("Account has no bound device profile")?;
    let storage_path = device::get_storage_path(None)?;
    device::write_profile(&storage_path, &profile)?;
    account.update_last_used();
    save_account(&account)?;
    Ok(profile)
}

/// Restore earliest storage.json backup (approximate "original" state)
pub fn restore_original_device() -> Result<String, String> {
    if let Some(current_id) = get_current_account_id()? {
        if let Ok(mut account) = load_account(&current_id) {
            if let Some(original) = crate::modules::device::load_global_original() {
                account.device_profile = Some(original);
                for h in account.device_history.iter_mut() {
                    h.is_current = false;
                }
                save_account(&account)?;
                return Ok(
                    "Reset current account bound profile to original (not applied to storage)"
                        .to_string(),
                );
            }
        }
    }
    Err("Original profile not found, cannot restore".to_string())
}

/// Get current account ID
pub fn get_current_account_id() -> Result<Option<String>, String> {
    let index = load_account_index()?;
    Ok(index.current_account_id)
}

/// Get currently active account details
pub fn get_current_account() -> Result<Option<Account>, String> {
    if let Some(id) = get_current_account_id()? {
        Ok(Some(load_account(&id)?))
    } else {
        Ok(None)
    }
}

/// Set current active account ID
pub fn set_current_account_id(account_id: &str) -> Result<(), String> {
    set_current_account_id_with_target(account_id, None)
}

/// Set current active account ID and target IDE
pub fn set_current_account_id_with_target(
    account_id: &str,
    target_ide: Option<&str>,
) -> Result<(), String> {
    let _lock = ACCOUNT_INDEX_LOCK
        .lock()
        .map_err(|e| format!("failed_to_acquire_lock: {}", e))?;
    let mut index = load_account_index()?;
    index.current_account_id = Some(account_id.to_string());
    index.current_target_ide = target_ide.map(|s| s.to_string());
    match target_ide {
        Some("classic") => index.current_classic_account_id = Some(account_id.to_string()),
        Some("ide") => index.current_ide_account_id = Some(account_id.to_string()),
        Some("agy") => index.current_agy_account_id = Some(account_id.to_string()),
        _ => {
            index.current_classic_account_id = Some(account_id.to_string());
        }
    }
    save_account_index(&index)
}

/// `detect_active_clients_status`, corrected by the running Antigravity app. The credential store
/// can already hold another account while the app keeps using the one it started with.
pub async fn active_clients_status() -> Result<crate::models::ActiveClientsStatus, String> {
    let live_email = crate::modules::local_quota::signed_in_email().await;
    tokio::task::spawn_blocking(move || {
        let mut status = detect_active_clients_status()?;
        if let Some(email) = live_email {
            apply_live_sign_in(&mut status, &email, &load_account_index()?.accounts);
        }
        Ok(status)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// An email this app does not manage leaves the detected account as it is.
fn apply_live_sign_in(
    status: &mut crate::models::ActiveClientsStatus,
    email: &str,
    accounts: &[crate::models::AccountSummary],
) {
    if let Some(account) = accounts
        .iter()
        .find(|a| a.email.eq_ignore_ascii_case(email.trim()))
    {
        status.classic_account_id = Some(account.id.clone());
        status.classic_email = Some(account.email.clone());
    }
}

/// 智能探查并获取经典款、Antigravity IDE、Antigravity CLI 三大客户端当前各自生效的账号状态
pub fn detect_active_clients_status() -> Result<crate::models::ActiveClientsStatus, String> {
    let index = load_account_index()?;
    let mut status = crate::models::ActiveClientsStatus {
        classic_account_id: None,
        classic_email: None,
        ide_account_id: index.current_ide_account_id.clone(),
        ide_email: None,
        agy_account_id: index.current_agy_account_id.clone(),
        agy_email: None,
    };

    // [FIX #3726] 针对探测出的外部 refresh_token 进行快速按需匹配（彻底杜绝全量加载数百个小文件与 SQLite 密集查询）
    let find_email_by_id = |id: &str| -> Option<String> {
        index
            .accounts
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.email.clone())
    };

    let find_by_rt = |rt: &str| -> Option<(String, String)> {
        if rt.is_empty() {
            return None;
        }

        // 优先在当前已知的候选账号中极速比对（绝大多数情况下命中，仅需读取 1~2 个小文件）
        let candidates = [
            index.current_ide_account_id.as_deref(),
            index.current_classic_account_id.as_deref(),
            index.current_agy_account_id.as_deref(),
            index.current_account_id.as_deref(),
        ];
        for candidate_id in candidates.into_iter().flatten() {
            if let Ok(acc) = load_account(candidate_id) {
                if acc.token.refresh_token == rt {
                    return Some((acc.id, acc.email));
                }
            }
        }

        // 未命中候选时，遍历索引进行懒加载匹配，找到即停
        for summary in &index.accounts {
            if let Ok(acc) = load_account(&summary.id) {
                if acc.token.refresh_token == rt {
                    return Some((acc.id, acc.email));
                }
            }
        }
        None
    };

    // 1. 探测 IDE 款当前账号 (state.vscdb)
    if let Ok(db_path) = crate::modules::db::get_db_path(Some("ide")) {
        if db_path.exists() {
            if let Ok(oauth_state) =
                crate::modules::migration::extract_oauth_state_from_file(&db_path)
            {
                if let Some((acc_id, acc_email)) = find_by_rt(&oauth_state.refresh_token) {
                    status.ide_account_id = Some(acc_id);
                    status.ide_email = Some(acc_email);
                }
            }
        }
    }
    if status.ide_account_id.is_none() {
        if let Some(ref id) = index.current_ide_account_id {
            status.ide_account_id = Some(id.clone());
            status.ide_email = find_email_by_id(id);
        }
    } else if status.ide_email.is_none() {
        if let Some(ref id) = status.ide_account_id {
            if let Some(email) = find_email_by_id(id) {
                status.ide_email = Some(email);
            }
        }
    }

    // 2. 读取底层凭据
    // CLI 专属独立文件凭据 (~/.gemini/antigravity-cli/antigravity-oauth-token)
    let cli_file_acc = crate::modules::integration::read_antigravity_cli_credentials()
        .first()
        .and_then(|st| find_by_rt(&st.refresh_token));

    // 经典款旧版 SQLite 数据库 (Antigravity < 2.0.0)
    let classic_db_acc = crate::modules::db::get_db_path(Some("classic"))
        .ok()
        .filter(|p| p.exists())
        .and_then(|p| crate::modules::migration::extract_oauth_state_from_file(&p).ok())
        .and_then(|st| find_by_rt(&st.refresh_token));

    // 判断经典款是否为 2.0+ 原生版本（>= 2.0.0 使用 Keyring，< 2.0.0 使用 SQLite）
    let is_classic_v2 =
        crate::modules::version::get_antigravity_version_with_path(Some("classic"), None)
            .map(|v| {
                crate::modules::version::compare_version(&v.short_version, "2.0.0")
                    != std::cmp::Ordering::Less
            })
            .unwrap_or(true);

    // 系统钥匙串（Keyring / Secret Service）：Antigravity 2.0+ 原生经典款与 CLI 共享的核心凭据
    let keyring_acc = if is_classic_v2 || cli_file_acc.is_none() {
        crate::modules::integration::read_from_system_keyring_only()
            .ok()
            .and_then(|st| find_by_rt(&st.refresh_token))
    } else {
        None
    };

    // Unified desktop credentials take precedence even after a CLI switch.
    let desktop = if is_classic_v2 {
        keyring_acc.clone()
    } else {
        classic_db_acc
    };
    if let Some((id, email)) = desktop {
        status.classic_account_id = Some(id);
        status.classic_email = Some(email);
    }

    // 4. 确定 CLI (agy) 当前账号
    if let Some((ref c_id, ref c_email)) = cli_file_acc {
        if index.current_target_ide.as_deref() == Some("agy")
            || index.current_agy_account_id.as_deref() == Some(c_id)
        {
            status.agy_account_id = Some(c_id.clone());
            status.agy_email = Some(c_email.clone());
        }
    }
    if status.agy_email.is_none() {
        if let Some((ref k_id, ref k_email)) = keyring_acc {
            if index.current_target_ide.as_deref() == Some("agy")
                || index.current_agy_account_id.as_deref() == Some(k_id)
            {
                status.agy_account_id = Some(k_id.clone());
                status.agy_email = Some(k_email.clone());
            }
        }
    }
    if status.agy_account_id.is_none() {
        if let Some(ref id) = index.current_agy_account_id {
            status.agy_account_id = Some(id.clone());
            status.agy_email = find_email_by_id(id);
        }
    } else if status.agy_email.is_none() {
        if let Some(ref id) = status.agy_account_id {
            if let Some(email) = find_email_by_id(id) {
                status.agy_email = Some(email);
            }
        }
    }

    if status.classic_account_id.is_none() {
        status.classic_account_id = index.current_account_id.clone();
        status.classic_email = status
            .classic_account_id
            .as_deref()
            .and_then(find_email_by_id);
    }
    Ok(status)
}

#[cfg(test)]
fn recover_after_quota_success(account: &mut Account) {
    if account.disabled {
        return;
    }
    let starting_rev = account.system_lock_revision;
    let _ = apply_probe_outcome(
        account,
        crate::modules::quota::BanProbeOutcome::Healthy,
        chrono::Utc::now().timestamp(),
        starting_rev,
    );
}

/// Update account quota
pub fn update_account_quota(account_id: &str, quota: QuotaData) -> Result<(), String> {
    let _account_write = lock_account_file_updates()?;
    let mut account = load_account(account_id)?;
    account.update_quota(quota);

    // --- Quota protection logic start ---
    if let Ok(config) = crate::modules::config::load_app_config() {
        if config.quota_protection.enabled {
            if let Some(ref q) = account.quota {
                let threshold = config.quota_protection.threshold_percentage as i32;

                let mut group_max_percentage: HashMap<String, i32> = HashMap::new();

                for model in &q.models {
                    if let Some(std_id) =
                        crate::proxy::common::model_mapping::normalize_to_standard_id(&model.name)
                    {
                        let entry = group_max_percentage.entry(std_id).or_insert(-1);
                        if model.percentage > *entry {
                            *entry = model.percentage;
                        }
                    }
                }

                for std_id in &config.quota_protection.monitored_models {
                    let lookup_key =
                        crate::proxy::common::model_mapping::normalize_to_standard_id(std_id)
                            .unwrap_or_else(|| std_id.clone());
                    let max_pct = group_max_percentage
                        .get(&lookup_key)
                        .cloned()
                        .unwrap_or(100);

                    if max_pct < threshold {
                        if !account.protected_models.contains(&lookup_key) {
                            crate::modules::logger::log_info(&format!(
                                "[Quota] Triggering model protection: {} (Group: {} Max: {}% < Thres: {}%)",
                                account.email, lookup_key, max_pct, threshold
                            ));
                            account.protected_models.insert(lookup_key.clone());
                        }
                    } else {
                        if account.protected_models.contains(&lookup_key) {
                            crate::modules::logger::log_info(&format!(
                                "[Quota] Model protection recovered: {} (Group: {} Max: {}% >= Thres: {}%)",
                                account.email, lookup_key, max_pct, threshold
                            ));
                            account.protected_models.remove(&lookup_key);
                        }
                    }
                }

                // [Compatibility] Migrate from account-level to model-level protection if previously disabled for quota
                if account.proxy_disabled
                    && !account.manual_proxy_disabled
                    && account
                        .proxy_disabled_reason
                        .as_ref()
                        .map_or(false, |r| r == "quota_protection")
                {
                    crate::modules::logger::log_info(&format!(
                        "[Quota] Migrating account {} from account-level to model-level protection",
                        account.email
                    ));
                    account.proxy_disabled = false;
                    account.proxy_disabled_reason = None;
                    account.proxy_disabled_at = None;
                }
            }
        } else {
            // [FIX] 当配额保护在全局关闭时，清空受保护模型列表，避免遗留历史锁
            if !account.protected_models.is_empty() {
                crate::modules::logger::log_info(&format!(
                    "[Quota] Quota protection disabled globally, clearing protected models for {}",
                    account.email
                ));
                account.protected_models.clear();
            }
        }
    }
    // --- Quota protection logic end ---

    // Quota snapshots may recover before an explicit long image lock expires. Other live
    // records retain the baseline percentage-based cleanup behavior.
    if let Some(ref q) = account.quota {
        let now = chrono::Utc::now().timestamp();
        account.live_limited_models.retain(|model_key, status| {
            if crate::proxy::rate_limit::is_active_persisted_long_image_limit(
                model_key, status, now,
            ) {
                return true;
            }
            let recovered = q.models.iter().any(|model| {
                let is_matching = model.name == *model_key
                    || crate::proxy::common::model_mapping::normalize_to_standard_id(&model.name)
                        .is_some_and(|standard| standard == *model_key);
                is_matching && model.percentage > 0
            });
            !recovered
        });
    }

    // Save account first
    save_account(&account)?;

    // [FIX] 同时更新索引文件中的摘要信息，确保列表页图标即时刷新
    {
        if let Ok(mut index) = load_account_index() {
            if let Some(summary) = index.accounts.iter_mut().find(|a| a.id == account_id) {
                summary.proxy_disabled = account.proxy_disabled;
                summary.protected_models = account.protected_models.clone();
                let _ = save_account_index(&index);
            }
        }
    }

    // [FIX] Trigger TokenManager account reload signal
    // This ensures in-memory protected_models are updated
    crate::proxy::server::trigger_account_reload(account_id);

    Ok(())
}

/// Toggle proxy disabled status for an account
pub fn toggle_proxy_status(
    account_id: &str,
    enable: bool,
    reason: Option<&str>,
) -> Result<(), String> {
    let _lock = ACCOUNT_INDEX_LOCK
        .lock()
        .map_err(|e| format!("failed_to_acquire_lock: {}", e))?;

    let mut account = load_account(account_id)?;

    account.manual_proxy_disabled = !enable;
    account.proxy_disabled = !enable;
    account.proxy_disabled_reason = if !enable {
        reason.map(|s| s.to_string())
    } else {
        None
    };
    account.proxy_disabled_at = if !enable {
        Some(chrono::Utc::now().timestamp())
    } else {
        None
    };

    save_account(&account)?;

    // Also update index summary
    let mut index = load_account_index()?;
    if let Some(summary) = index.accounts.iter_mut().find(|a| a.id == account_id) {
        summary.proxy_disabled = !enable;
        save_account_index(&index)?;
    }

    Ok(())
}

/// Find account ID by email (from index)
pub fn find_account_id_by_email(email: &str) -> Option<String> {
    load_account_index()
        .ok()?
        .accounts
        .into_iter()
        .find(|a| a.email == email)
        .map(|a| a.id)
}

pub fn mark_account_forbidden(account_id: &str, reason: &str) -> Result<(), String> {
    if crate::models::account::is_non_account_403_error(reason) {
        crate::modules::logger::log_warn("Skipping non-account 403 lock");
        return Ok(());
    }
    let _lock = ACCOUNT_INDEX_LOCK
        .lock()
        .map_err(|e| format!("failed_to_acquire_lock: {}", e))?;

    let mut account = load_account(account_id)?;
    let now = chrono::Utc::now().timestamp();

    if account.banned {
        return Ok(());
    }

    if let Some(info) = AccountBanInfo::classify_text(reason) {
        apply_ban_state(&mut account, &info, now);
        save_account(&account)?;
        if let Ok(mut index) = load_account_index() {
            if let Some(summary) = index.accounts.iter_mut().find(|a| a.id == account_id) {
                summary.proxy_disabled = true;
                let _ = save_account_index(&index);
            }
        }
        crate::proxy::server::trigger_account_reload(account_id);
        crate::modules::log_bridge::emit_accounts_refreshed();
        return Ok(());
    }

    if classify_lock_reason(reason) == AccountLockKind::Validation {
        apply_validation_block(&mut account, reason, now);
        save_account(&account)?;
        if let Ok(mut index) = load_account_index() {
            if let Some(summary) = index.accounts.iter_mut().find(|a| a.id == account_id) {
                summary.proxy_disabled = true;
                let _ = save_account_index(&index);
            }
        }
        crate::proxy::server::trigger_account_reload(account_id);
        crate::modules::log_bridge::emit_accounts_refreshed();
        return Ok(());
    }

    if let Some(url) = extract_action_url(reason) {
        account.validation_url = Some(url);
    }

    // 1. Update quota status
    if let Some(ref mut q) = account.quota {
        q.is_forbidden = true;
        q.forbidden_reason = Some(reason.to_string());
    } else {
        account.quota = Some(crate::models::QuotaData {
            models: Vec::new(),
            last_updated: now,
            subscription_tier: None,
            is_forbidden: true,
            forbidden_reason: Some(reason.to_string()),
            model_forwarding_rules: std::collections::HashMap::new(),
            quota_groups: None,
        });
    }

    // 2. Disable proxy for this account and invalidate pre-lock probe cooldown
    if !account.manual_proxy_disabled {
        account.proxy_disabled = true;
        let formatted_reason = if reason.starts_with("Forbidden (403):") {
            reason.to_string()
        } else {
            format!("Forbidden (403): {}", reason)
        };
        account.proxy_disabled_reason = Some(formatted_reason);
        account.proxy_disabled_at = Some(now);
    }
    account.last_ban_probed_at = None;
    account.probe_state = None;
    bump_system_lock_revision(&mut account);

    save_account(&account)?;

    // 3. Update index summary
    let mut index = load_account_index()?;
    if let Some(summary) = index.accounts.iter_mut().find(|a| a.id == account_id) {
        summary.proxy_disabled = true;
        save_account_index(&index)?;
    }

    crate::proxy::server::trigger_account_reload(account_id);
    // 4. Notify frontend to refresh account list
    crate::modules::log_bridge::emit_accounts_refreshed();

    Ok(())
}

/// Export accounts by IDs (for backup/migration)
pub fn export_accounts_by_ids(
    account_ids: &[String],
) -> Result<crate::models::AccountExportResponse, String> {
    use crate::models::{AccountExportItem, AccountExportResponse};

    let accounts = list_accounts()?;

    let export_items: Vec<AccountExportItem> = accounts
        .into_iter()
        .filter(|acc| account_ids.contains(&acc.id))
        .map(|acc| AccountExportItem {
            email: acc.email,
            refresh_token: acc.token.refresh_token,
        })
        .collect();

    Ok(AccountExportResponse {
        accounts: export_items,
    })
}

/// Export all accounts' refresh_tokens (legacy, kept for compatibility)
#[allow(dead_code)]
pub fn export_accounts() -> Result<Vec<(String, String)>, String> {
    let accounts = list_accounts()?;
    let mut exports = Vec::new();

    for account in accounts {
        exports.push((account.email, account.token.refresh_token));
    }

    Ok(exports)
}

type ProbeFuture = std::pin::Pin<
    Box<dyn std::future::Future<Output = crate::modules::quota::BanProbeOutcome> + Send>,
>;
type QuotaFuture = std::pin::Pin<
    Box<
        dyn std::future::Future<Output = crate::error::AppResult<(QuotaData, Option<String>)>>
            + Send,
    >,
>;

fn probe_transport(
    access_token: String,
    project_id: Option<String>,
    account_id: Option<String>,
    email: Option<String>,
) -> ProbeFuture {
    Box::pin(async move {
        crate::modules::quota::probe_account_ban(
            &access_token,
            project_id.as_deref(),
            account_id.as_deref(),
            email.as_deref(),
        )
        .await
    })
}

fn quota_transport(
    access_token: String,
    email: String,
    project_id: Option<String>,
    account_id: Option<String>,
) -> QuotaFuture {
    Box::pin(async move {
        modules::fetch_quota_with_cache(
            &access_token,
            &email,
            project_id.as_deref(),
            account_id.as_deref(),
        )
        .await
    })
}

/// Quota query with retry (moved from commands to modules for reuse)
pub async fn fetch_quota_with_retry(account: &mut Account) -> crate::error::AppResult<QuotaData> {
    fetch_quota_with_retry_ext(account, false).await
}

/// 强制进行权威数据面封禁探针的配额刷新（供单账号手动刷新等显式用户意图使用）
pub async fn fetch_quota_with_retry_forced(
    account: &mut Account,
) -> crate::error::AppResult<QuotaData> {
    fetch_quota_with_retry_ext(account, true).await
}

pub async fn fetch_quota_with_retry_ext(
    account: &mut Account,
    force_probe: bool,
) -> crate::error::AppResult<QuotaData> {
    fetch_quota_with_retry_ext_with(account, force_probe, probe_transport, quota_transport).await
}

async fn fetch_quota_with_retry_ext_with<P, FQ>(
    account: &mut Account,
    force_probe: bool,
    mut probe: P,
    mut fetch_quota: FQ,
) -> crate::error::AppResult<QuotaData>
where
    P: FnMut(String, Option<String>, Option<String>, Option<String>) -> ProbeFuture,
    FQ: FnMut(String, String, Option<String>, Option<String>) -> QuotaFuture,
{
    use crate::error::AppError;
    use crate::modules::oauth;

    // 1. Time-based check - ensure Token is valid first
    let token = match oauth::ensure_fresh_token(&account.token, Some(&account.id)).await {
        Ok(t) => t,
        Err(e) => {
            if e.contains("invalid_grant") {
                modules::logger::log_error(&format!(
                    "Disabling account {} due to invalid_grant during token refresh (quota check)",
                    account.email
                ));
                account.disabled = true;
                account.disabled_at = Some(chrono::Utc::now().timestamp());
                account.disabled_reason = Some(format!("invalid_grant: {}", e));
                let _ = save_account(account);
                crate::proxy::server::trigger_account_reload(&account.id);
            }
            return Err(AppError::OAuth(e));
        }
    };

    if token.access_token != account.token.access_token {
        modules::logger::log_info(&format!("Time-based Token refresh: {}", account.email));
        account.token = token.clone();

        let name = if account.name.is_none()
            || account.name.as_ref().is_some_and(|n| n.trim().is_empty())
        {
            match oauth::get_user_info(&token.access_token, Some(&account.id)).await {
                Ok(user_info) => user_info.get_display_name(),
                Err(_) => None,
            }
        } else {
            account.name.clone()
        };

        account.name = name.clone();
        upsert_account(account.email.clone(), name, token.clone()).map_err(AppError::Account)?;
    }

    // 0. Supplement display name (if missing or upper step failed)
    if account.name.is_none() || account.name.as_ref().is_some_and(|n| n.trim().is_empty()) {
        modules::logger::log_info(&format!(
            "Account {} missing display name, attempting to fetch...",
            account.email
        ));
        match oauth::get_user_info(&account.token.access_token, Some(&account.id)).await {
            Ok(user_info) => {
                let display_name = user_info.get_display_name();
                modules::logger::log_info(&format!(
                    "Successfully fetched display name: {:?}",
                    display_name
                ));
                account.name = display_name.clone();
                if let Err(e) =
                    upsert_account(account.email.clone(), display_name, account.token.clone())
                {
                    modules::logger::log_warn(&format!("Failed to save display name: {}", e));
                }
            }
            Err(e) => {
                modules::logger::log_warn(&format!("Failed to fetch display name: {}", e));
            }
        }
    }

    // 1.4 为数据面探针补齐 project 上下文（控制面 loadCodeAssist 不作为解封依据）
    let probe_project_id = match account
        .token
        .project_id
        .as_deref()
        .map(str::trim)
        .filter(|pid| !pid.is_empty())
    {
        Some(pid) => Some(pid.to_string()),
        None => {
            crate::modules::quota::resolve_project_id(
                &account.token.access_token,
                &account.email,
                Some(&account.id),
            )
            .await
        }
    };

    // 1.5 数据面权威封禁/恢复探针（移植上游智能冷却与锁优先级）
    let now = chrono::Utc::now().timestamp();
    let should_probe = if force_probe {
        true
    } else if account.banned {
        account
            .last_ban_probed_at
            .map_or(true, |ts| now.saturating_sub(ts) >= 3600)
    } else if has_non_model_forbidden_lock(account) {
        account.probe_state == Some(crate::models::AccountProbeState::Healthy)
            || account
                .last_ban_probed_at
                .map_or(true, |ts| now.saturating_sub(ts) >= 21600)
    } else if account.validation_blocked {
        account.is_validation_reprobe_due(now)
    } else {
        account
            .last_ban_probed_at
            .map_or(true, |ts| now.saturating_sub(ts) >= 21600)
    };

    if should_probe {
        let starting_lock_revision = account.system_lock_revision;
        let outcome = probe(
            account.token.access_token.clone(),
            probe_project_id.clone(),
            Some(account.id.clone()),
            Some(account.email.clone()),
        )
        .await;
        let commit = commit_probe_outcome(account, outcome, now, starting_lock_revision)
            .await
            .map_err(AppError::Account)?;
        if let Some(quota) = commit.blocked_quota {
            return Ok(quota);
        }
    } else if let Some(blocked) = blocked_quota_for_current_lock(account) {
        return Ok(blocked);
    }

    // 2. 仅在探针未判定封禁或验证阻断后拉取配额
    let result: crate::error::AppResult<(QuotaData, Option<String>)> = fetch_quota(
        account.token.access_token.clone(),
        account.email.clone(),
        probe_project_id.clone(),
        Some(account.id.clone()),
    )
    .await;

    if let Ok((ref _q, ref project_id)) = result {
        if project_id.is_some() && *project_id != account.token.project_id {
            modules::logger::log_info(&format!(
                "Detected project_id update ({}), saving...",
                account.email
            ));
            account.token.project_id = project_id.clone();
            if let Err(e) = upsert_account(
                account.email.clone(),
                account.name.clone(),
                account.token.clone(),
            ) {
                modules::logger::log_warn(&format!("Failed to sync project_id: {}", e));
            }
        }
    }

    // 3. Handle 401 error
    if let Err(AppError::Network(_, status)) = result {
        if let Some(code) = status {
            if code == 401 {
                modules::logger::log_warn(&format!(
                    "401 Unauthorized for {}, forcing refresh...",
                    account.email
                ));

                let token_res = match oauth::refresh_access_token_with_client(
                    &account.token.refresh_token,
                    Some(&account.id),
                    account.token.oauth_client_key.as_deref(),
                )
                .await
                {
                    Ok(t) => t,
                    Err(e) => {
                        if e.contains("invalid_grant") {
                            modules::logger::log_error(&format!(
                                "Disabling account {} due to invalid_grant during forced refresh (quota check)",
                                account.email
                            ));
                            account.disabled = true;
                            account.disabled_at = Some(chrono::Utc::now().timestamp());
                            account.disabled_reason = Some(format!("invalid_grant: {}", e));
                            let _ = save_account(account);
                            crate::proxy::server::trigger_account_reload(&account.id);
                        }
                        return Err(AppError::OAuth(e));
                    }
                };

                let new_token = TokenData::new(
                    token_res.access_token.clone(),
                    account.token.refresh_token.clone(),
                    token_res.expires_in,
                    account.token.email.clone(),
                    account.token.project_id.clone(),
                    None,
                    account.token.is_gcp_tos,
                    token_res.id_token.clone(),
                )
                .with_oauth_client_key(
                    token_res
                        .oauth_client_key
                        .clone()
                        .or_else(|| account.token.oauth_client_key.clone()),
                );

                let name = if account.name.is_none()
                    || account.name.as_ref().is_some_and(|n| n.trim().is_empty())
                {
                    match oauth::get_user_info(&token_res.access_token, Some(&account.id)).await {
                        Ok(user_info) => user_info.get_display_name(),
                        Err(_) => None,
                    }
                } else {
                    account.name.clone()
                };

                account.token = new_token.clone();
                account.name = name.clone();
                upsert_account(account.email.clone(), name, new_token.clone())
                    .map_err(AppError::Account)?;

                let retry_result: crate::error::AppResult<(QuotaData, Option<String>)> =
                    fetch_quota(
                        new_token.access_token.clone(),
                        account.email.clone(),
                        account.token.project_id.clone(),
                        Some(account.id.clone()),
                    )
                    .await;

                if let Ok((ref _q, ref project_id)) = retry_result {
                    if project_id.is_some() && *project_id != account.token.project_id {
                        modules::logger::log_info(&format!(
                            "Detected update of project_id after retry ({}), saving...",
                            account.email
                        ));
                        account.token.project_id = project_id.clone();
                        let _ = upsert_account(
                            account.email.clone(),
                            account.name.clone(),
                            account.token.clone(),
                        );
                    }
                }

                if let Err(AppError::Network(_, status)) = retry_result {
                    if let Some(code) = status {
                        if code == 403 {
                            let mut q = QuotaData::new();
                            q.is_forbidden = true;
                            q.forbidden_reason =
                                Some("Forbidden (403): Quota query denied".to_string());
                            return Ok(q);
                        }
                    }
                }

                match retry_result {
                    Ok((q, _)) => {
                        return Ok(q);
                    }
                    Err(e) => {
                        if is_validation_required_error(&e) {
                            mark_validation_blocked(account, &e.to_string());
                        }
                        if let Some(cached) = recover_cached_quota_on_rate_limit(account, &e) {
                            mark_validation_blocked(account, &format_rate_limit_block_reason(&e));
                            modules::logger::log_warn(&format!(
                                "Quota API rate-limited for {}, using cached model list as fallback",
                                account.email
                            ));
                            return Ok(cached);
                        }
                        return Err(e);
                    }
                }
            }
        }
    }

    match result {
        Ok((q, _)) => Ok(q),
        Err(e) => {
            if is_validation_required_error(&e) {
                mark_validation_blocked(account, &e.to_string());
            }
            if let Some(cached) = recover_cached_quota_on_rate_limit(account, &e) {
                mark_validation_blocked(account, &format_rate_limit_block_reason(&e));
                modules::logger::log_warn(&format!(
                    "Quota API rate-limited for {}, using cached model list as fallback",
                    account.email
                ));
                return Ok(cached);
            }
            Err(e)
        }
    }
}

#[derive(Serialize)]
pub struct RefreshStats {
    pub total: usize,
    pub success: usize,
    pub failed: usize,
    pub details: Vec<String>,
}

/// Re-probe old 403s except during an active validation cooldown.
fn should_skip_forbidden_in_batch_refresh(account: &Account, now: i64) -> bool {
    account.quota.as_ref().is_some_and(|q| q.is_forbidden)
        && account.validation_blocked
        && now < account.validation_blocked_until.unwrap_or(0)
}

/// Core logic to batch refresh all account quotas (decoupled from Tauri status)
pub async fn refresh_all_quotas_logic() -> Result<RefreshStats, String> {
    use futures::future::join_all;
    use std::sync::Arc;
    use tokio::sync::Semaphore;

    const MAX_CONCURRENT: usize = 5;
    let start = std::time::Instant::now();

    crate::modules::logger::log_info(&format!(
        "Starting batch refresh of all account quotas (Concurrent mode, max: {})",
        MAX_CONCURRENT
    ));
    let accounts = list_accounts()?;

    let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT));
    let now = chrono::Utc::now().timestamp();

    let tasks: Vec<_> = accounts
        .into_iter()
        .filter(|account| !should_skip_forbidden_in_batch_refresh(account, now))
        .map(|mut account| {
            let email = account.email.clone();
            let account_id = account.id.clone();
            let permit = semaphore.clone();
            async move {
                let _guard = permit.acquire().await.unwrap();
                crate::modules::logger::log_info(&format!("  - Processing {}", email));
                match fetch_quota_with_retry(&mut account).await {
                    Ok(quota) => {
                        if let Err(e) = update_account_quota(&account_id, quota) {
                            let msg = format!("Account {}: Save quota failed - {}", email, e);
                            crate::modules::logger::log_error(&msg);
                            Err(msg)
                        } else {
                            crate::modules::logger::log_info(&format!("    Success {}", email));
                            Ok(())
                        }
                    }
                    Err(e) => {
                        let msg = format!("Account {}: Fetch quota failed - {}", email, e);
                        crate::modules::logger::log_error(&msg);
                        Err(msg)
                    }
                }
            }
        })
        .collect();

    let total = tasks.len();
    let results = join_all(tasks).await;

    let mut success = 0;
    let mut failed = 0;
    let mut details = Vec::new();

    for result in results {
        match result {
            Ok(()) => success += 1,
            Err(msg) => {
                failed += 1;
                details.push(msg);
            }
        }
    }

    let elapsed = start.elapsed();
    crate::modules::logger::log_info(&format!(
        "Batch refresh completed: {} success, {} failed, took: {}ms",
        success,
        failed,
        elapsed.as_millis()
    ));

    // After quota refresh, immediately check and trigger warmup for weekly recovered models
    tokio::spawn(async {
        check_and_trigger_warmup_for_recovered_models().await;
    });

    Ok(RefreshStats {
        total,
        success,
        failed,
        details,
    })
}

/// Check and trigger warmup for models that have recovered to 100%
/// Called automatically after quota refresh to enable immediate warmup
pub async fn check_and_trigger_warmup_for_recovered_models() {
    let accounts = match list_accounts() {
        Ok(acc) => acc,
        Err(_) => return,
    };

    // Load config to check if scheduled warmup is enabled
    let app_config = match crate::modules::config::load_app_config() {
        Ok(cfg) => cfg,
        Err(_) => return,
    };

    if !app_config.scheduled_warmup.enabled {
        return;
    }

    crate::modules::logger::log_info(&format!(
        "[Warmup] Checking {} accounts for recovered models after quota refresh...",
        accounts.len()
    ));

    for account in accounts {
        // Skip disabled accounts
        if account.disabled || account.proxy_disabled {
            continue;
        }

        // Trigger warmup check for this account
        crate::modules::scheduler::trigger_warmup_for_account(&account).await;
    }
}
