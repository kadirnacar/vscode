use serde_json::Value;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn fail(message: impl std::fmt::Display) -> ! {
    panic!("Tauri server bundle validation failed: {message}");
}

fn required_string<'a>(product: &'a Value, field: &str, product_path: &Path) -> &'a str {
    product
        .get(field)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| fail(format!("missing non-empty product.json field '{field}' in {}", product_path.display())))
}

fn require_executable(path: &Path) {
    let metadata = fs::metadata(path)
        .unwrap_or_else(|error| fail(format!("required server executable {} is missing: {error}", path.display())));
    if !metadata.is_file() {
        fail(format!("required server executable is not a regular file: {}", path.display()));
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            fail(format!("required server executable has no executable bit: {}", path.display()));
        }
    }
}

fn require_architecture(path: &Path, expected_arch: &str) {
    let output = Command::new("/usr/bin/lipo")
        .arg("-archs")
        .arg(path)
        .output()
        .unwrap_or_else(|error| fail(format!("could not inspect Mach-O architecture for {}: {error}", path.display())));
    if !output.status.success() {
        fail(format!(
            "lipo could not inspect {}: {}",
            path.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let architectures = String::from_utf8_lossy(&output.stdout);
    if !architectures.split_whitespace().any(|arch| arch == expected_arch) {
        fail(format!(
            "{} does not contain required {expected_arch} architecture (found: {})",
            path.display(),
            architectures.trim()
        ));
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=tauri.conf.json");
    println!("cargo:rerun-if-changed=resources/vscode-server-web");
    println!("cargo:rerun-if-changed=resources/vscode-server-web/product.json");
    println!("cargo:rerun-if-changed=resources/vscode-server-web/bin/code-server-oss");
    println!("cargo:rerun-if-changed=resources/vscode-server-web/node");
    println!("cargo:rerun-if-env-changed=VSCODE_TAURI_SERVER_DIR");

    tauri_build::build();

    let profile = env::var("PROFILE").unwrap_or_default();
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let release = profile == "release";
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR missing"));
    let server_dir = manifest_dir.join("resources").join("vscode-server-web");
    let product_path = server_dir.join("product.json");

    if !product_path.is_file() {
        if release {
            fail(format!(
                "release builds require a staged server package at {}. Run copy-server-bundle.sh first.",
                server_dir.display()
            ));
        }

        println!("cargo:warning=No staged VS Code server package; debug startup will show the setup screen.");
        println!("cargo:rustc-env=VSCODE_TAURI_EXPECTED_SERVER_COMMIT=");
        println!("cargo:rustc-env=VSCODE_TAURI_EXPECTED_SERVER_VERSION=");
        return;
    }

    let bytes = fs::read(&product_path)
        .unwrap_or_else(|error| fail(format!("could not read {}: {error}", product_path.display())));
    let product: Value = serde_json::from_slice(&bytes)
        .unwrap_or_else(|error| fail(format!("invalid JSON in {}: {error}", product_path.display())));
    let commit = required_string(&product, "commit", &product_path);
    let version = required_string(&product, "version", &product_path);

    let launcher = server_dir.join("bin").join("code-server-oss");
    let node = server_dir.join("node");
    require_executable(&launcher);
    require_executable(&node);

    if !server_dir.join("out").join("server-main.js").is_file() {
        fail(format!("server-main.js is missing from {}", server_dir.display()));
    }
    if !server_dir.join("node_modules").is_dir() {
        fail(format!("node_modules is missing from {}", server_dir.display()));
    }
    if !server_dir.join("extensions").is_dir() {
        fail(format!("extensions directory is missing from {}", server_dir.display()));
    }
    if server_dir.join("extensions").join("copilot").exists() {
        fail("GitHub Copilot Chat must not be bundled in the default Tauri runtime");
    }
    if product.get("defaultChatAgent").is_some() {
        fail("packaged product.json must not declare a defaultChatAgent for the Tauri runtime");
    }
    let has_copilot_chat_auto_update = product
        .get("builtInExtensionsEnabledWithAutoUpdates")
        .and_then(Value::as_array)
        .is_some_and(|extensions| extensions.iter().any(|extension| {
            extension.as_str().is_some_and(|id| id.eq_ignore_ascii_case("github.copilot-chat"))
        }));
    if has_copilot_chat_auto_update {
        fail("packaged product.json must not auto-update the omitted GitHub.copilot-chat extension");
    }
    let has_copilot_chat_auth_grant = product
        .get("trustedExtensionAuthAccess")
        .and_then(Value::as_object)
        .is_some_and(|providers| providers.values().any(|extensions| {
            extensions.as_array().is_some_and(|ids| ids.iter().any(|extension| {
                extension.as_str().is_some_and(|id| id.eq_ignore_ascii_case("github.copilot-chat"))
            }))
        }));
    if has_copilot_chat_auth_grant {
        fail("packaged product.json must not grant auth access to the omitted GitHub.copilot-chat extension");
    }

    if release {
        if target_os != "macos" || target_arch != "aarch64" {
            fail(format!(
                "the current production bundle target is macOS Apple Silicon (expected macos/aarch64, got {target_os}/{target_arch})"
            ));
        }
        require_architecture(&node, "arm64");
    }

    println!("cargo:rustc-env=VSCODE_TAURI_EXPECTED_SERVER_COMMIT={commit}");
    println!("cargo:rustc-env=VSCODE_TAURI_EXPECTED_SERVER_VERSION={version}");
    println!("cargo:warning=Validated staged VS Code server package: commit={commit} version={version}");
}
