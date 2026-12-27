mod bundle;
mod error;
mod file_lock;
mod instance;
mod profile;
mod runtime;

pub(crate) use bundle::{resolve_server_directory, SERVER_EXECUTABLE};

#[cfg(test)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ServerBundleIdentity {
    pub(crate) commit: String,
    pub(crate) version: String,
}

#[cfg(test)]
pub(crate) fn validate_server_bundle_directory(
    directory: &std::path::Path,
    expected_commit: &str,
    expected_version: &str,
) -> std::io::Result<ServerBundleIdentity> {
    let identity =
        bundle::validate_server_bundle_directory(directory, expected_commit, expected_version)?;
    Ok(ServerBundleIdentity {
        commit: identity.commit,
        version: identity.version,
    })
}
pub(crate) use error::{ServerBoundaryError, ServerBoundaryErrorKind};
pub(crate) use instance::{
    acquire_if_last_live_instance, current_instance_id, has_live_other_instances,
    instance_data_directory, load_initial_payload, recover_inactive_instance_runtimes,
    validate_initial_payload, InstanceLease, INITIAL_PAYLOAD_ENV, INSTANCE_ID_ENV,
};

#[cfg(test)]
pub(crate) fn parse_initial_payload(contents: &str) -> std::io::Result<Vec<(String, String)>> {
    instance::parse_initial_payload(contents)
}

pub(crate) use profile::{
    load_or_create_connection_token, load_or_create_server_port, prepare_private_directory,
    read_persisted_server_port, restore_tauri_chat_features,
};

pub(crate) use runtime::{
    shutdown_managed_server, stop_managed_server, stop_server, verify_active_runtime_lock,
    wait_for_tcp_listener, RuntimeAttachment, RuntimeLock, ServerProcess, RUNTIME_LOCK_FILE,
    STARTUP_TIMEOUT,
};

#[cfg(test)]
pub(crate) use runtime::{
    parse_listening_port, parse_port_token, parse_runtime_record, process_entry_matches_record,
    stop_child_preserving_handle, RuntimeRecord,
};
