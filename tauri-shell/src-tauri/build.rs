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
        .unwrap_or_else(|| {
            fail(format!(
                "missing non-empty product.json field '{field}' in {}",
                product_path.display()
            ))
        })
}

fn require_file(path: &Path, description: &str, require_unix_executable: bool) {
    let metadata = fs::metadata(path).unwrap_or_else(|error| {
        fail(format!(
            "required {description} {} is missing: {error}",
            path.display()
        ))
    });
    if !metadata.is_file() {
        fail(format!(
            "required {description} is not a regular file: {}",
            path.display()
        ));
    }

    #[cfg(unix)]
    if require_unix_executable {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            fail(format!(
                "required server executable has no executable bit: {}",
                path.display()
            ));
        }
    }
}

fn require_macho_architecture(path: &Path, expected_arch: &str) {
    let output = Command::new("/usr/bin/lipo")
        .arg("-archs")
        .arg(path)
        .output()
        .unwrap_or_else(|error| {
            fail(format!(
                "could not inspect Mach-O architecture for {}: {error}",
                path.display()
            ))
        });
    if !output.status.success() {
        fail(format!(
            "lipo could not inspect {}: {}",
            path.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let architectures = String::from_utf8_lossy(&output.stdout);
    if !architectures
        .split_whitespace()
        .any(|arch| arch == expected_arch)
    {
        fail(format!(
            "{} does not contain required {expected_arch} architecture (found: {})",
            path.display(),
            architectures.trim()
        ));
    }
}

fn require_elf_x86_64(path: &Path) {
    let bytes = fs::read(path).unwrap_or_else(|error| {
        fail(format!("could not read Linux Node runtime {}: {error}", path.display()))
    });
    if bytes.len() < 20 || &bytes[..4] != b"\x7fELF" || bytes[5] != 1 {
        fail(format!(
            "{} is not a valid little-endian ELF runtime",
            path.display()
        ));
    }
    let machine = u16::from_le_bytes([bytes[18], bytes[19]]);
    if machine != 0x003e {
        fail(format!(
            "{} is not an x86_64 ELF runtime (e_machine=0x{machine:04x})",
            path.display()
        ));
    }
}

fn require_pe_x86_64(path: &Path) {
    let bytes = fs::read(path).unwrap_or_else(|error| {
        fail(format!("could not read Windows Node runtime {}: {error}", path.display()))
    });
    if bytes.len() < 0x40 || &bytes[..2] != b"MZ" {
        fail(format!("{} is not a valid Windows PE runtime", path.display()));
    }
    let pe_offset = u32::from_le_bytes(bytes[0x3c..0x40].try_into().unwrap()) as usize;
    let signature_end = pe_offset.checked_add(6).unwrap_or(usize::MAX);
    if signature_end > bytes.len() || &bytes[pe_offset..pe_offset + 4] != b"PE\0\0" {
        fail(format!("{} has an invalid PE signature", path.display()));
    }
    let machine = u16::from_le_bytes([bytes[pe_offset + 4], bytes[pe_offset + 5]]);
    if machine != 0x8664 {
        fail(format!(
            "{} is not an x86_64 PE runtime (machine=0x{machine:04x})",
            path.display()
        ));
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=tauri.conf.json");
    println!("cargo:rerun-if-changed=resources/vscode-server-web");
    println!("cargo:rerun-if-changed=resources/vscode-server-web/product.json");
    println!("cargo:rerun-if-changed=resources/vscode-server-web/bin/code-server-oss");
    println!("cargo:rerun-if-changed=resources/vscode-server-web/bin/code-server-oss.cmd");
    println!("cargo:rerun-if-changed=resources/vscode-server-web/node");
    println!("cargo:rerun-if-changed=resources/vscode-server-web/node.exe");
    println!("cargo:rerun-if-env-changed=VSCODE_TAURI_SERVER_DIR");

    tauri_build::build();

    let profile = env::var("PROFILE").unwrap_or_default();
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let release = profile == "release";
    let manifest_dir =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR missing"));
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

    let bytes = fs::read(&product_path).unwrap_or_else(|error| {
        fail(format!(
            "could not read {}: {error}",
            product_path.display()
        ))
    });
    let product: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| {
        fail(format!(
            "invalid JSON in {}: {error}",
            product_path.display()
        ))
    });
    let commit = required_string(&product, "commit", &product_path);
    let version = required_string(&product, "version", &product_path);

    let (launcher_name, node_name) = if target_os == "windows" {
        ("code-server-oss.cmd", "node.exe")
    } else {
        ("code-server-oss", "node")
    };
    let launcher = server_dir.join("bin").join(launcher_name);
    let node = server_dir.join(node_name);
    let require_unix_executable = target_os == "macos" || target_os == "linux";
    require_file(&launcher, "server launcher", require_unix_executable);
    require_file(&node, "Node runtime", require_unix_executable);

    if !server_dir.join("out").join("server-main.js").is_file() {
        fail(format!(
            "server-main.js is missing from {}",
            server_dir.display()
        ));
    }
    if !server_dir.join("node_modules").is_dir() {
        fail(format!(
            "node_modules is missing from {}",
            server_dir.display()
        ));
    }
    if !server_dir.join("extensions").is_dir() {
        fail(format!(
            "extensions directory is missing from {}",
            server_dir.display()
        ));
    }

    if release {
        match (target_os.as_str(), target_arch.as_str()) {
            ("macos", "aarch64") => require_macho_architecture(&node, "arm64"),
            ("linux", "x86_64") => require_elf_x86_64(&node),
            ("windows", "x86_64") => require_pe_x86_64(&node),
            _ => fail(format!(
                "unsupported release bundle target {target_os}/{target_arch}; supported targets are macos/aarch64, linux/x86_64 and windows/x86_64"
            )),
        }
    }

    println!("cargo:rustc-env=VSCODE_TAURI_EXPECTED_SERVER_COMMIT={commit}");
    println!("cargo:rustc-env=VSCODE_TAURI_EXPECTED_SERVER_VERSION={version}");
    println!(
        "cargo:warning=Validated staged VS Code server package: commit={commit} version={version} target={target_os}/{target_arch}"
    );
}
