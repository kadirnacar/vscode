use crate::commands::native_menu::{NativeMenuItem, NativeMenuModel};
use crate::server::{
    acquire_if_last_live_instance, has_live_other_instances, instance_data_directory,
    parse_initial_payload, parse_listening_port, parse_port_token, parse_runtime_record,
    prepare_private_directory, validate_server_bundle_directory, verify_active_runtime_lock,
    InstanceLease, RuntimeLock, ServerProcess,
};

fn create_test_server_bundle() -> std::path::PathBuf {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let root = std::env::temp_dir().join(format!("tauri-server-bundle-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(root.join("bin")).unwrap();
    fs::create_dir_all(root.join("out")).unwrap();
    fs::create_dir_all(root.join("node_modules")).unwrap();
    fs::create_dir_all(root.join("extensions")).unwrap();
    fs::write(
        root.join("product.json"),
        r#"{"commit":"test-commit","version":"1.152.0"}"#,
    )
    .unwrap();
    for executable in [root.join("bin").join("code-server-oss"), root.join("node")] {
        fs::write(&executable, "#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fs::write(root.join("out").join("server-main.js"), "/* test */").unwrap();
    root
}

#[test]
fn release_bundle_validator_accepts_complete_matching_package() {
    let root = create_test_server_bundle();
    let identity = validate_server_bundle_directory(&root, "test-commit", "1.152.0").unwrap();
    assert_eq!(identity.commit, "test-commit");
    assert_eq!(identity.version, "1.152.0");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn release_bundle_validator_rejects_commit_mismatch() {
    let root = create_test_server_bundle();
    let error = validate_server_bundle_directory(&root, "different-commit", "1.152.0").unwrap_err();
    assert!(error.to_string().contains("server commit mismatch"));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn release_bundle_validator_rejects_version_mismatch() {
    let root = create_test_server_bundle();
    let error = validate_server_bundle_directory(&root, "test-commit", "1.151.0").unwrap_err();
    assert!(error.to_string().contains("server version mismatch"));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn release_bundle_validator_rejects_missing_node_runtime() {
    let root = create_test_server_bundle();
    std::fs::remove_file(root.join("node")).unwrap();
    assert!(validate_server_bundle_directory(&root, "test-commit", "1.152.0").is_err());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn release_bundle_validator_rejects_missing_launcher() {
    let root = create_test_server_bundle();
    std::fs::remove_file(root.join("bin").join("code-server-oss")).unwrap();
    assert!(validate_server_bundle_directory(&root, "test-commit", "1.152.0").is_err());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn release_bundle_validator_rejects_missing_server_main() {
    let root = create_test_server_bundle();
    std::fs::remove_file(root.join("out").join("server-main.js")).unwrap();
    assert!(validate_server_bundle_directory(&root, "test-commit", "1.152.0").is_err());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn parses_extension_host_agent_port() {
    assert_eq!(
        parse_listening_port("Extension host agent listening on 43127"),
        Some(43127)
    );
}

#[test]
fn parses_server_bound_port() {
    assert_eq!(
        parse_listening_port("Server bound to 127.0.0.1:53659 (IPv4)"),
        Some(53659)
    );
}

#[test]
fn parses_web_ui_url_port() {
    assert_eq!(
        parse_listening_port("Web UI available at http://localhost:52972?tkn=secret"),
        Some(52972)
    );
}

#[test]
fn ignores_invalid_or_unrelated_lines() {
    assert_eq!(parse_listening_port("Starting server"), None);
    assert_eq!(
        parse_listening_port("Extension host agent listening on nope"),
        None
    );
    assert_eq!(
        parse_listening_port("Server bound to 127.0.0.1:nope (IPv4)"),
        None
    );
    assert_eq!(parse_port_token("0 (IPv4)"), None);
}

#[cfg(unix)]
#[test]
fn folder_url_preserves_token_and_encodes_special_path_characters() {
    use crate::workspace::build_open_target_url;
    use std::fs;
    use url::Url;

    let folder = std::env::temp_dir().join("Project Folder").join("çalışma");
    fs::create_dir_all(&folder).unwrap();
    let base = Url::parse("http://127.0.0.1:43127/?tkn=secret-token").unwrap();
    let target = build_open_target_url(&base, std::slice::from_ref(&folder)).unwrap();
    let query: std::collections::HashMap<String, String> = target
        .query_pairs()
        .map(|(key, value)| (key.into(), value.into()))
        .collect();

    assert_eq!(query.get("tkn").map(String::as_str), Some("secret-token"));
    let canonical_folder = fs::canonicalize(&folder).unwrap();
    let expected = canonical_folder.to_string_lossy().into_owned();
    assert_eq!(query.get("folder"), Some(&expected));
    assert!(query.get("folder").unwrap().starts_with('/'));
    assert!(!query.get("folder").unwrap().starts_with("file://"));
    let _ = fs::remove_dir_all(folder.parent().unwrap());
}
#[cfg(unix)]
#[test]
fn folder_query_uses_absolute_remote_path_not_file_uri() {
    use crate::workspace::build_open_target_url;
    use std::fs;
    use url::Url;

    let folder =
        std::env::temp_dir().join(format!("tauri folder query ç-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&folder).unwrap();
    let canonical = fs::canonicalize(&folder).unwrap();
    let base = Url::parse("http://127.0.0.1:43127/?tkn=secret-token").unwrap();
    let target = build_open_target_url(&base, std::slice::from_ref(&folder)).unwrap();
    let query: std::collections::HashMap<String, String> = target
        .query_pairs()
        .map(|(key, value)| (key.into(), value.into()))
        .collect();

    let expected_folder = canonical.to_string_lossy().into_owned();
    assert_eq!(query.get("folder"), Some(&expected_folder));
    assert!(query.get("folder").unwrap().starts_with('/'));
    assert!(!query.get("folder").unwrap().starts_with("file://"));
    assert_eq!(query.get("tkn").map(String::as_str), Some("secret-token"));
    let _ = fs::remove_dir_all(folder);
}

#[cfg(unix)]
#[test]
fn file_url_uses_workbench_payload_and_preserves_token() {
    use crate::workspace::build_open_target_url;
    use std::fs;
    use url::Url;

    let parent = std::env::temp_dir().join("Tauri Source Folder ç");
    fs::create_dir_all(&parent).unwrap();
    let file = parent.join("hello world.ts");
    fs::write(&file, "export const value = 1;\n").unwrap();
    let base = Url::parse("http://127.0.0.1:43127/?tkn=secret-token").unwrap();
    let target = build_open_target_url(&base, std::slice::from_ref(&file)).unwrap();
    let query: std::collections::HashMap<String, String> = target
        .query_pairs()
        .map(|(key, value)| (key.into(), value.into()))
        .collect();

    assert_eq!(query.get("tkn").map(String::as_str), Some("secret-token"));
    let canonical_parent = fs::canonicalize(&parent).unwrap();
    let expected_parent = canonical_parent.to_string_lossy().into_owned();
    assert_eq!(query.get("folder"), Some(&expected_parent));
    assert!(!query.get("folder").unwrap().starts_with("file://"));
    let payload: serde_json::Value = serde_json::from_str(query.get("payload").unwrap()).unwrap();
    assert_eq!(payload[0][0], "openFile");
    let remote_uri = payload[0][1].as_str().unwrap();
    assert!(remote_uri.starts_with("vscode-remote://127.0.0.1:43127/"));
    assert!(remote_uri.contains("hello%20world.ts"));
    assert!(remote_uri.contains("Tauri%20Source%20Folder%20%C3%A7"));
    let _ = fs::remove_file(file);
    let _ = fs::remove_dir(parent);
}

#[cfg(unix)]
#[test]
fn workspace_url_preserves_token_and_uses_workspace_query() {
    use crate::workspace::build_open_target_url;
    use std::fs;
    use url::Url;

    let root = std::env::temp_dir().join(format!("tauri-workspace-open-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&root).unwrap();
    let workspace = root.join("sample Project.code-workspace");
    fs::write(&workspace, r#"{"folders":[]}"#).unwrap();
    let base = Url::parse("http://127.0.0.1:43127/?tkn=secret-token").unwrap();
    let target = build_open_target_url(&base, std::slice::from_ref(&workspace)).unwrap();
    let query: std::collections::HashMap<String, String> = target
        .query_pairs()
        .map(|(key, value)| (key.into(), value.into()))
        .collect();

    assert_eq!(query.get("tkn").map(String::as_str), Some("secret-token"));
    let canonical_workspace = fs::canonicalize(&workspace).unwrap();
    let expected_workspace = canonical_workspace.to_string_lossy().into_owned();
    assert_eq!(query.get("workspace"), Some(&expected_workspace));
    assert!(query.get("workspace").unwrap().starts_with('/'));
    assert!(!query.get("workspace").unwrap().starts_with("file://"));
    assert!(!query.contains_key("payload"));
    assert!(!query.contains_key("folder"));
    let _ = fs::remove_dir_all(root);
}

#[cfg(unix)]
#[test]
fn finder_multi_file_payload_keeps_files_from_different_directories() {
    use crate::workspace::build_open_target_url;
    use std::fs;
    use url::Url;

    let root = std::env::temp_dir().join(format!("tauri-multi-open-{}", uuid::Uuid::new_v4()));
    let first_dir = root.join("one");
    let second_dir = root.join("two");
    fs::create_dir_all(&first_dir).unwrap();
    fs::create_dir_all(&second_dir).unwrap();
    let first = first_dir.join("first.ts");
    let second = second_dir.join("second.py");
    fs::write(&first, "export const first = 1;\n").unwrap();
    fs::write(&second, "second = 2\n").unwrap();
    let base = Url::parse("http://127.0.0.1:43127/?tkn=secret-token").unwrap();
    let target = build_open_target_url(&base, &[first.clone(), second.clone()]).unwrap();
    let query: std::collections::HashMap<String, String> = target
        .query_pairs()
        .map(|(key, value)| (key.into(), value.into()))
        .collect();
    let payload: serde_json::Value = serde_json::from_str(query.get("payload").unwrap()).unwrap();

    assert_eq!(query.get("tkn").map(String::as_str), Some("secret-token"));
    assert!(!query.contains_key("folder"));
    assert_eq!(payload.as_array().unwrap().len(), 2);
    assert_eq!(payload[0][0], "openFile");
    assert_eq!(payload[1][0], "openFile");
    assert!(payload[0][1].as_str().unwrap().ends_with("/one/first.ts"));
    assert!(payload[1][1].as_str().unwrap().ends_with("/two/second.py"));
    let _ = fs::remove_dir_all(root);
}

#[cfg(unix)]
#[test]
fn finder_multi_file_payload_preserves_common_parent_context() {
    use crate::workspace::build_open_target_url;
    use std::fs;
    use url::Url;

    let root =
        std::env::temp_dir().join(format!("tauri-multi-same-parent-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&root).unwrap();
    let first = root.join("first.rs");
    let second = root.join("second.rs");
    fs::write(&first, "fn first() {}\n").unwrap();
    fs::write(&second, "fn second() {}\n").unwrap();
    let base = Url::parse("http://127.0.0.1:43127/?tkn=secret-token").unwrap();
    let target = build_open_target_url(&base, &[first.clone(), second.clone()]).unwrap();
    let query: std::collections::HashMap<String, String> = target
        .query_pairs()
        .map(|(key, value)| (key.into(), value.into()))
        .collect();
    let payload: serde_json::Value = serde_json::from_str(query.get("payload").unwrap()).unwrap();

    assert_eq!(query.get("tkn").map(String::as_str), Some("secret-token"));
    let canonical_root = fs::canonicalize(&root).unwrap();
    let expected_parent = canonical_root.to_string_lossy().into_owned();
    assert_eq!(query.get("folder"), Some(&expected_parent));
    assert!(query.get("folder").unwrap().starts_with('/'));
    assert!(!query.get("folder").unwrap().starts_with("file://"));
    assert_eq!(payload.as_array().unwrap().len(), 2);
    let _ = fs::remove_dir_all(root);
}

#[cfg(unix)]
#[test]
fn workspace_is_preferred_in_a_mixed_finder_open_batch() {
    use crate::workspace::build_open_target_url;
    use std::fs;
    use url::Url;

    let root = std::env::temp_dir().join(format!("tauri-mixed-open-{}", uuid::Uuid::new_v4()));
    let folder = root.join("project");
    fs::create_dir_all(&folder).unwrap();
    let workspace = root.join("sample.code-workspace");
    fs::write(&workspace, r#"{"folders":[]}"#).unwrap();
    let base = Url::parse("http://127.0.0.1:43127/?tkn=secret-token").unwrap();
    let target = build_open_target_url(&base, &[folder.clone(), workspace.clone()]).unwrap();
    let query: std::collections::HashMap<String, String> = target
        .query_pairs()
        .map(|(key, value)| (key.into(), value.into()))
        .collect();

    assert!(query.contains_key("workspace"));
    assert!(!query.contains_key("folder"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn parses_running_runtime_record() {
    let record = parse_runtime_record(
            "state=running\npid=12345\npgid=12345\nsession=abc123\nserver_executable=/Applications/Code/bin/code-server-oss\n",
        )
        .expect("valid running record should parse");
    assert_eq!(record.pid, 12345);
    assert_eq!(record.pgid, 12345);
    assert_eq!(record.session_id, "abc123");
    assert_eq!(
        record.server_executable,
        std::path::PathBuf::from("/Applications/Code/bin/code-server-oss")
    );
}

#[test]
fn parses_starting_runtime_record_for_spawn_race_recovery() {
    let record = parse_runtime_record(
            "state=starting\npid=0\npgid=0\nsession=abc123\nserver_executable=/Applications/Code/bin/code-server-oss\n",
        )
        .expect("starting record should parse");
    assert_eq!(record.state, "starting");
    assert_eq!(record.session_id, "abc123");
}

#[test]
fn parses_clean_stopped_runtime_record() {
    let record =
        parse_runtime_record("state=stopped\npid=0\npgid=0\nsession=\nserver_executable=\n")
            .expect("stopped record should parse");
    assert_eq!(record.state, "stopped");
}

#[test]
fn rejects_unsafe_or_incomplete_runtime_records() {
    assert!(parse_runtime_record(
        "state=running\npid=1\npgid=1\nsession=x\nserver_executable=/tmp/code-server\n"
    )
    .is_none());
    assert!(parse_runtime_record(
        "state=running\npid=100\npgid=101\nsession=x\nserver_executable=/tmp/code-server\n"
    )
    .is_none());
}

#[cfg(unix)]
#[test]
fn recovery_matches_exact_running_launcher_pid_and_session() {
    use crate::server::{process_entry_matches_record, RuntimeRecord};
    use std::path::PathBuf;

    let record = RuntimeRecord {
        state: "running".to_string(),
        pid: 12345,
        pgid: 12345,
        session_id: "session-abc".to_string(),
        server_executable: PathBuf::from("/Applications/Code/bin/code-server-oss"),
    };
    let command =
        "/bin/bash /Applications/Code/bin/code-server-oss --logsPath /tmp/sessions/session-abc";
    assert!(process_entry_matches_record(
        &record, 12345, 12345, 12345, command
    ));
}

#[cfg(unix)]
#[test]
fn recovery_accepts_verified_server_descendant_after_launcher_exit() {
    use crate::server::{process_entry_matches_record, RuntimeRecord};
    use std::path::PathBuf;

    let record = RuntimeRecord {
        state: "running".to_string(),
        pid: 12345,
        pgid: 12345,
        session_id: "session-abc".to_string(),
        server_executable: PathBuf::from("/Applications/Code/bin/code-server-oss"),
    };
    let command = "/Applications/Code/node /Applications/Code/out/server-main.js --logsPath /tmp/sessions/session-abc";
    assert!(process_entry_matches_record(
        &record, 12346, 12345, 12345, command
    ));
}

#[cfg(unix)]
#[test]
fn recovery_rejects_reused_leader_pid_with_unrelated_command() {
    use crate::server::{process_entry_matches_record, RuntimeRecord};
    use std::path::PathBuf;

    let record = RuntimeRecord {
        state: "running".to_string(),
        pid: 12345,
        pgid: 12345,
        session_id: "session-abc".to_string(),
        server_executable: PathBuf::from("/Applications/Code/bin/code-server-oss"),
    };
    let command = "/usr/bin/unrelated-process --session session-abc";
    assert!(!process_entry_matches_record(
        &record, 12345, 12345, 12345, command
    ));
    assert!(!process_entry_matches_record(
        &record, 12345, 12346, 12345, command
    ));
}

#[cfg(unix)]
#[test]
fn starting_record_can_recover_session_scoped_launcher_before_pid_write() {
    use crate::server::{process_entry_matches_record, RuntimeRecord};
    use std::path::PathBuf;

    let record = RuntimeRecord {
        state: "starting".to_string(),
        pid: 0,
        pgid: 0,
        session_id: "session-abc".to_string(),
        server_executable: PathBuf::from("/Applications/Code/bin/code-server-oss"),
    };
    let command =
        "/bin/bash /Applications/Code/bin/code-server-oss --logsPath /tmp/sessions/session-abc";
    assert!(process_entry_matches_record(
        &record, 22222, 22222, 22222, command
    ));
}

#[cfg(unix)]
#[test]
fn failed_group_shutdown_retains_child_handle_for_retry() {
    use crate::server::stop_child_preserving_handle;
    use std::process::Command;

    let child = Command::new("/bin/sleep")
        .arg("30")
        .spawn()
        .expect("sleep should spawn");
    let mut child_guard = Some(child);
    let stopped = stop_child_preserving_handle(&mut child_guard, |_child| {
        Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "simulated group timeout",
        ))
    });
    let retained = child_guard.is_some();
    if let Some(child) = child_guard.as_mut() {
        let _ = child.kill();
        let _ = child.wait();
    }
    assert!(!stopped);
    assert!(retained, "failed shutdown must preserve the Child handle");
}

#[cfg(unix)]
#[test]
fn successful_group_shutdown_clears_child_handle_after_reap() {
    use crate::server::stop_child_preserving_handle;
    use std::process::Command;

    let child = Command::new("/usr/bin/true")
        .spawn()
        .expect("true should spawn");
    let mut child_guard = Some(child);
    let stopped = stop_child_preserving_handle(&mut child_guard, |_child| Ok(()));
    assert!(stopped);
    assert!(child_guard.is_none());
}

#[cfg(unix)]
#[test]
fn malformed_runtime_lock_is_not_silently_overwritten() {
    let lock_path = std::env::temp_dir().join(format!(
        "code-tauri-corrupt-test-{}.lock",
        uuid::Uuid::new_v4()
    ));
    std::fs::write(&lock_path, "state=running\npid=not-a-pid\n").unwrap();
    let error = match RuntimeLock::acquire(&lock_path) {
        Err(error) => error,
        Ok(lock) => {
            drop(lock);
            panic!("malformed lock metadata must fail closed");
        }
    };
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    let preserved = std::fs::read_to_string(&lock_path).unwrap();
    assert!(preserved.contains("not-a-pid"));
    let _ = std::fs::remove_file(lock_path);
}

#[cfg(unix)]
#[test]
fn runtime_lock_is_exclusive_and_released_on_drop() {
    let lock_path =
        std::env::temp_dir().join(format!("code-tauri-test-{}.lock", uuid::Uuid::new_v4()));
    let first = RuntimeLock::acquire(&lock_path).expect("first lock should succeed");
    let second_error = match RuntimeLock::acquire(&lock_path) {
        Err(error) => error,
        Ok(second_lock) => {
            drop(second_lock);
            panic!("second lock should be rejected while first lock is held");
        }
    };
    assert_eq!(second_error.kind(), std::io::ErrorKind::WouldBlock);
    drop(first);
    let third = RuntimeLock::acquire(&lock_path).expect("lock should be released after drop");
    drop(third);
    let _ = std::fs::remove_file(lock_path);
}

#[test]
fn workbench_server_port_is_allocated_once_and_reused() {
    use crate::server::load_or_create_server_port;
    use std::fs;

    let directory = std::env::temp_dir().join(format!(
        "code-tauri-server-port-test-{}",
        uuid::Uuid::new_v4()
    ));
    fs::create_dir_all(&directory).unwrap();

    let first =
        load_or_create_server_port(&directory).expect("first port allocation should succeed");
    let second = load_or_create_server_port(&directory).expect("persisted port should be reusable");

    assert_ne!(first, 0);
    assert_eq!(
        first, second,
        "server port must remain stable across launches"
    );
    assert_eq!(
        fs::read_to_string(directory.join("server-port"))
            .unwrap()
            .trim(),
        first.to_string()
    );
    let _ = fs::remove_dir_all(directory);
}

#[test]
fn occupied_persisted_workbench_port_fails_without_rotating_origin() {
    use crate::server::load_or_create_server_port;
    use std::fs;
    use std::net::TcpListener;

    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let occupied_port = listener.local_addr().unwrap().port();
    let directory = std::env::temp_dir().join(format!(
        "code-tauri-server-port-occupied-test-{}",
        uuid::Uuid::new_v4()
    ));
    fs::create_dir_all(&directory).unwrap();
    let port_path = directory.join("server-port");
    fs::write(&port_path, format!("{occupied_port}\n")).unwrap();

    let error = load_or_create_server_port(&directory).expect_err("occupied port must fail closed");
    assert_eq!(error.kind(), std::io::ErrorKind::AddrInUse);
    assert_eq!(
        fs::read_to_string(&port_path).unwrap().trim(),
        occupied_port.to_string()
    );

    drop(listener);
    let _ = fs::remove_dir_all(directory);
}

#[test]
fn invalid_persisted_workbench_port_fails_closed() {
    use crate::server::load_or_create_server_port;
    use std::fs;

    let directory = std::env::temp_dir().join(format!(
        "code-tauri-server-port-invalid-test-{}",
        uuid::Uuid::new_v4()
    ));
    fs::create_dir_all(&directory).unwrap();
    let port_path = directory.join("server-port");
    fs::write(&port_path, "0\n").unwrap();

    let error = load_or_create_server_port(&directory).expect_err("zero port must be rejected");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(fs::read_to_string(&port_path).unwrap(), "0\n");
    let _ = fs::remove_dir_all(directory);
}

#[test]
fn native_menu_model_deserializes_nested_vs_code_actions() {
    let model: NativeMenuModel = serde_json::from_str(r#"{
            "menus": [
                {"id":"file","title":"File","items":[
                    {"kind":"action","actionToken":"action-1","title":"Open File…","enabled":true,"accelerator":"Cmd+O"},
                    {"kind":"separator"},
                    {"kind":"submenu","title":"Open Recent","items":[
                        {"kind":"action","actionToken":"action-2","title":"Project","enabled":true}
                    ]}
                ]},
                {"id":"window","title":"Window","items":[]}
            ],
            "preferences": [
                {"kind":"action","actionToken":"action-3","title":"Settings","enabled":true,"checked":false}
            ]
        }"#).expect("native menu IPC model should deserialize");

    assert_eq!(model.menus.len(), 2);
    assert_eq!(model.menus[0].id, "file");
    assert_eq!(model.menus[0].items.len(), 3);
    assert_eq!(model.preferences.len(), 1);

    let NativeMenuItem::Action { action_token, .. } = &model.menus[0].items[0] else {
        panic!("first File menu item should be an action");
    };
    assert_eq!(action_token, "action-1");

    let NativeMenuItem::Submenu { items, .. } = &model.menus[0].items[2] else {
        panic!("third File menu item should be a submenu");
    };
    let NativeMenuItem::Action { action_token, .. } = &items[0] else {
        panic!("nested Open Recent item should be an action");
    };
    assert_eq!(action_token, "action-2");

    let NativeMenuItem::Action { action_token, .. } = &model.preferences[0] else {
        panic!("Preferences item should be an action");
    };
    assert_eq!(action_token, "action-3");
}

#[test]
fn native_menu_model_preserves_action_state_and_snake_case_tokens() {
    let model: NativeMenuModel = serde_json::from_str(
        r#"{
            "menus": [{
                "id": "edit",
                "title": "Edit",
                "items": [{
                    "kind": "action",
                    "action_token": "cut-command",
                    "title": "Cut",
                    "enabled": false,
                    "checked": true,
                    "accelerator": "Cmd+X"
                }]
            }]
        }"#,
    )
    .expect("snake_case action token alias and menu state should deserialize");

    let NativeMenuItem::Action {
        action_token,
        title,
        enabled,
        checked,
        accelerator,
    } = &model.menus[0].items[0]
    else {
        panic!("Edit menu item should be an action");
    };

    assert_eq!(action_token, "cut-command");
    assert_eq!(title, "Cut");
    assert!(!*enabled);
    assert_eq!(*checked, Some(true));
    assert_eq!(accelerator.as_deref(), Some("Cmd+X"));
}

#[test]
fn native_menu_model_rejects_actions_without_tokens() {
    let result = serde_json::from_str::<NativeMenuModel>(
        r#"{
            "menus": [{
                "id": "file",
                "title": "File",
                "items": [{
                    "kind": "action",
                    "title": "Open File…",
                    "enabled": true
                }]
            }]
        }"#,
    );
    assert!(
        result.is_err(),
        "every action must carry its Workbench callback token"
    );
}

#[test]
fn native_menu_model_rejects_unknown_item_kinds() {
    let result = serde_json::from_str::<NativeMenuModel>(
        r#"{
            "menus": [{"id":"file","title":"File","items":[{"kind":"unknown"}]}]
        }"#,
    );
    assert!(
        result.is_err(),
        "unknown native menu item variants must fail closed"
    );
}

#[cfg(unix)]
#[test]
fn new_tauri_windows_share_one_reh_runtime_and_hold_independent_window_leases() {
    use std::fs;

    let root = std::env::temp_dir().join(format!(
        "code-tauri-shared-runtime-{}",
        uuid::Uuid::new_v4()
    ));
    prepare_private_directory(&root).unwrap();

    let secondary_id = uuid::Uuid::new_v4().simple().to_string();
    let primary_dir = instance_data_directory(&root, "primary");
    let secondary_dir = instance_data_directory(&root, &secondary_id);
    assert_eq!(primary_dir, root);
    assert_ne!(primary_dir, secondary_dir);

    let primary_lease = InstanceLease::acquire(&root, "primary").unwrap();
    assert!(!has_live_other_instances(&root, "primary").unwrap());

    let secondary_lease = InstanceLease::acquire(&root, &secondary_id).unwrap();
    assert!(has_live_other_instances(&root, "primary").unwrap());
    assert!(has_live_other_instances(&root, &secondary_id).unwrap());
    assert!(acquire_if_last_live_instance(&root, "primary")
        .unwrap()
        .is_none());

    // Both application windows coordinate through one shared REH ownership
    // record rather than creating per-window server locks and ports.
    let shared_lock_path = root.join("runtime.lock");
    let shared_lock = RuntimeLock::acquire(&shared_lock_path).unwrap();
    let second_owner = RuntimeLock::acquire_without_recovery(&shared_lock_path);
    assert!(matches!(
        second_owner,
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock
    ));

    drop(shared_lock);
    secondary_lease.release().unwrap();
    assert!(!has_live_other_instances(&root, "primary").unwrap());
    drop(secondary_lease);
    let registry_guard = acquire_if_last_live_instance(&root, "primary")
        .unwrap()
        .expect("last-window shutdown must retain the registry guard");
    drop(registry_guard);
    drop(primary_lease);
    let _ = fs::remove_dir_all(root);
}

#[cfg(unix)]
#[test]
fn shared_workbench_attachment_rejects_stopped_and_malformed_runtime_records() {
    let path = std::env::temp_dir().join(format!(
        "code-tauri-attach-verification-{}.lock",
        uuid::Uuid::new_v4()
    ));
    std::fs::write(
        &path,
        "state=stopped\npid=0\npgid=0\nsession=\nserver_executable=\n",
    )
    .unwrap();
    assert!(!verify_active_runtime_lock(&path).unwrap());

    std::fs::write(&path, "state=running\npid=not-a-pid\n").unwrap();
    let error = verify_active_runtime_lock(&path).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    let _ = std::fs::remove_file(path);
}

#[test]
fn attached_tauri_window_reuses_the_shared_workbench_origin() {
    let root = std::env::temp_dir().join(format!(
        "code-tauri-attached-window-test-{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&root).unwrap();

    let runtime_lock_path = root.join("runtime.lock");
    let runtime_owner = RuntimeLock::acquire_without_recovery(&runtime_lock_path).unwrap();
    let runtime_attachment =
        crate::server::RuntimeAttachment::open(&runtime_lock_path).unwrap();
    drop(runtime_owner);

    let url = url::Url::parse("http://127.0.0.1:61939/?tkn=shared-token").unwrap();
    let state = ServerProcess::attached(url.clone(), None, runtime_attachment);

    assert_eq!(state.current_workbench_url().unwrap(), Some(url));
    assert!(!state.owns_shared_runtime());

    drop(state);
    let _ = std::fs::remove_dir_all(root);
}
#[test]
fn new_window_payload_accepts_only_known_vs_code_window_metadata() {
    let payload = parse_initial_payload(
        r#"[["profile","Work"],["extensionDevelopmentPath","/tmp/extension"],["debugId","session-1"]]"#,
    )
    .unwrap();
    assert_eq!(payload.len(), 3);
    assert_eq!(payload[0], ("profile".to_string(), "Work".to_string()));

    assert!(parse_initial_payload(r#"[["userDataDir","/tmp/private"]]"#).is_err());
    assert!(parse_initial_payload(r#"[["profile","bad\nvalue"]]"#).is_err());
}
