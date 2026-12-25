mod bundle;
mod profile;
mod runtime;

#[cfg(test)]
pub(crate) use bundle::validate_server_bundle_directory;
pub(crate) use bundle::{resolve_server_directory, SERVER_EXECUTABLE};

pub(crate) use profile::{
    load_or_create_server_port, prepare_private_directory, restore_tauri_chat_features,
    set_file_permissions_private,
};

pub(crate) use runtime::{
    stop_managed_server, stop_server, stream_server_output, wait_for_server_port,
    wait_for_tcp_listener, RuntimeLock, ServerProcess, HTTP_READY_TIMEOUT, RUNTIME_LOCK_FILE,
    STARTUP_TIMEOUT,
};

#[cfg(test)]
pub(crate) use runtime::{
    parse_listening_port, parse_port_token, parse_runtime_record, process_entry_matches_record,
    stop_child_preserving_handle, RuntimeRecord,
};
